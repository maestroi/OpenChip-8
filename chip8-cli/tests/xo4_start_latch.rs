//! Fix: Chicken Scratch's documented start key must reach the maze with ONE
//! press, whenever the title is up — including while the title animates. The
//! ROM animates its title for ~253 frames and only polls the keypad (key 6 via
//! Ex9E/ExA1) from ~frame 255, so a player who follows the on-screen "E/6
//! start" and taps E at ~1 s has that tap dropped: the title settles static and
//! reads as a hang, and the maze only appears after a second E. The fix latches
//! a key press until the emulator observes it (chip8-core Keys + cpu), so the
//! single early tap is delivered into the ROM's polling window.
//!
//! Red before the fix: one E at ~1 s leaves the title up — no maze wall run.
//! Ground truth is the increment check's own criterion (20+ consecutive FULL
//! BLOCK █, as the maze wall renders); the title card's longest lit run is 11 px
//! (measured), the maze 64, so the threshold separates them cleanly.
//! Driven through a real tmux pane at the check's 140x45 size (checks/README.md).

use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_chip8-cli");

fn sleep(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// 20+ consecutive FULL BLOCK (U+2588) — the check's maze-wall criterion.
fn has_maze(s: &str) -> bool {
    let mut run = 0usize;
    for ch in s.chars() {
        if ch == '\u{2588}' {
            run += 1;
            if run >= 20 {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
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
fn one_start_key_while_title_animates_reaches_the_maze() {
    let p = Pane::new(
        "latch",
        140,
        45,
        &format!("{BIN}; echo APP-EXITED; sleep 60"),
    );

    // The ROM list, with Chicken Scratch present (the check's `wait 8s`).
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if p.capture().contains("Chicken Scratch") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Chicken Scratch never appeared in the list:\n{}",
            p.capture()
        );
        sleep(200);
    }

    // Select it (list index 4: Down x4 + Enter) exactly as the check does.
    p.send(&["Down", "Down", "Down", "Down", "Enter"]);
    // Let the title animation start, then tap E ONCE while it animates.
    sleep(1000);
    p.send(&["e"]);

    // The maze must appear from that single press (the check allows 15 s; the
    // ROM polls from ~4.2 s, so the latched tap lands well inside this).
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut last = String::new();
    while Instant::now() < deadline {
        last = p.capture();
        if has_maze(&last) {
            return; // one early E reached the maze
        }
        sleep(500);
    }
    panic!(
        "one E press during the title animation never reached the maze \
         (no 20+ consecutive █ within 15 s):\n{last}"
    );
}
