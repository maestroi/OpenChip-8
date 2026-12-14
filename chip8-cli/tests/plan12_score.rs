//! PLAN item 12: Super Square's crash screen shows the final score as
//! readable text in the status line, on screen from the crash until W
//! restarts. The ROM's own drawScore draws FX30 bighex glyphs (a no-op in
//! our F-dispatch) at half-block pixels that `grep [0-9]` can never match,
//! so the status line is the readable surface (the item allows it).
//! Score byte: ROM reset stores 255 at 0x252 (`A252 60FF F055`), +1 per
//! pattern spawn, wraps to 0 at the first death (measured death screen
//! "000"). Red before the fix: the status line carries no score at all.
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
    fn send(&self, keys: &[&str]) {
        let st = Command::new("tmux")
            .arg("send-keys")
            .arg("-t")
            .arg(&self.name)
            .args(keys)
            .status()
            .expect("send-keys");
        assert!(st.success(), "send-keys {keys:?} failed");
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
fn supersquare_crash_status_line_shows_the_score() {
    let p = Pane::new(
        "sq",
        150,
        45,
        &format!(
            "{BIN} {}; echo APP-EXITED; sleep 60",
            rom("supersquare.ch8")
        ),
    );
    sleep(1500);
    p.send(&["W"]);
    // The unsteered game dies ~frame 1001 (~16.7 s at 500 instr/frame,
    // timer_div 5); wait for the screen to go static exactly like the item
    // check, so the assertions land on the crash screen, not mid-play.
    let mut prev = String::new();
    let mut stable = 0;
    let mut cap = String::new();
    for _ in 0..25 {
        sleep(1000);
        cap = p.capture();
        if cap == prev {
            stable += 1;
        } else {
            stable = 0;
        }
        prev = cap.clone();
        if stable >= 2 {
            break;
        }
    }
    assert!(stable >= 2, "screen never went static:\n{cap}");
    let status = cap.lines().last().unwrap_or("").to_string();
    assert!(
        status.contains("score:"),
        "crash status line shows no score: {status}"
    );
    assert!(
        status.chars().any(|c| c.is_ascii_digit()),
        "status line has no digit: {status}"
    );
    // Still there a second later: the crash screen holds until W restarts.
    sleep(1000);
    let cap2 = p.capture();
    let status2 = cap2.lines().last().unwrap_or("").to_string();
    assert!(
        status2.contains("score:") && status2.chars().any(|c| c.is_ascii_digit()),
        "score vanished from the crash screen: {status2}"
    );
}
