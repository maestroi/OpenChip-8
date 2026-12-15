//! fix (hires on standard-width terminals): a 128x64 picture in half-block
//! cells is 64 columns wide (each cell carries a 2x2 pixel block), so hires
//! games must accept >=64 columns with rows >=33 unchanged, and the too-small
//! message for hires must say 64x33 — not the doubled 128x33 that refused
//! every 80-column SSH terminal. Red before the fix: 80x35 shows
//! "terminal too small: need 128x33" and no picture at all.
//! Driven through real tmux panes at explicit sizes (checks/README.md rule).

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

fn has_picture(s: &str) -> bool {
    s.contains('\u{2580}')  // ▀
        || s.contains('\u{2584}')  // ▄
        || s.contains('\u{2588}')  // █
        || s.contains('\u{2598}')  // ▘ quadrant upper left
        || s.contains('\u{259d}')  // ▝ quadrant upper right
        || s.contains('\u{2596}')  // ▖ quadrant lower left
        || s.contains('\u{2597}')  // ▗ quadrant lower right
        || s.contains('\u{259a}')  // ▚
        || s.contains('\u{259e}') // ▞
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
fn hires_picture_fits_in_80x35() {
    let p = Pane::new(
        "hires80",
        80,
        35,
        &format!("{BIN} {}; sleep 30", rom("skyward.ch8")),
    );
    sleep(2000);
    let cap = p.capture();
    assert!(
        !cap.to_lowercase().contains("too small"),
        "80x35 still refuses the 128x64 picture:\n{cap}"
    );
    assert!(has_picture(&cap), "80x35 draws no picture:\n{cap}");
    assert!(
        cap.contains("skyward.ch8"),
        "80x35 shows no status line:\n{cap}"
    );
}

#[test]
fn hires_too_small_says_64x33() {
    let p = Pane::new(
        "hires40",
        40,
        35,
        &format!("{BIN} {}; sleep 30", rom("skyward.ch8")),
    );
    sleep(1500);
    let cap = p.capture();
    assert!(
        cap.contains("too small"),
        "40x35 is genuinely too small for hires but says nothing:\n{cap}"
    );
    assert!(
        cap.contains("64x33"),
        "hires too-small message must say 64x33 (not the doubled 128x33):\n{cap}"
    );
}
