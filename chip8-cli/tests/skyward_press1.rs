//! fix item (hires on standard-width terminals): the item's check captures the
//! 80x35 screen of roms/skyward.ch8 and requires the start prompt "press 1"
//! to be on it (no "terminal too small"). Skyward's title is ROM pixels drawn
//! in half-blocks, so the ASCII surface that must offer the prompt is the
//! status line's key help — expected string "press 1" from the item's check,
//! not from our output. Red before the wording fix: the status line says
//! "1 start, WASD move" and the capture holds no "press 1". Driven through a
//! real tmux pane at the item's exact size (checks/README.md rule).

use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_chip8-cli");

fn sleep(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn rom(name: &str) -> String {
    format!("{}/../roms/{name}", env!("CARGO_MANIFEST_DIR"))
}

struct Pane {
    name: String,
}

impl Pane {
    fn new(tag: &str, x: u32, y: u32, cmd: &str) -> Pane {
        static N: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "q8-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        );
        let st = Command::new("tmux")
            .args([
                "new-session",
                "-d",
                "-s",
                &name,
                "-x",
                &x.to_string(),
                "-y",
                &y.to_string(),
                cmd,
            ])
            .status()
            .expect("tmux available");
        assert!(st.success(), "tmux new-session {name} failed");
        sleep(200);
        Pane { name }
    }
    fn capture(&self) -> String {
        let out = Command::new("tmux")
            .args(["capture-pane", "-p", "-t", &self.name])
            .output()
            .expect("capture-pane");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        let _ = Command::new("tmux")
            .args(["kill-session", "-t", &self.name])
            .status();
    }
}

#[test]
fn status_offers_press_1_at_80x35() {
    let p = Pane::new(
        "press1",
        80,
        35,
        &format!("{BIN} {}; sleep 30", rom("skyward.ch8")),
    );
    sleep(2000);
    let cap = p.capture();
    assert!(
        !cap.to_lowercase().contains("too small"),
        "80x35 refuses the hires picture:\n{cap}"
    );
    assert!(
        cap.contains("press 1"),
        "80x35 screen never offers the start prompt 'press 1':\n{cap}"
    );
    assert!(
        cap.contains("skyward.ch8"),
        "80x35 shows no status line:\n{cap}"
    );
}
