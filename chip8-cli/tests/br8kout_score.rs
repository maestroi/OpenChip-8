//! Br8kout score visibility (fix item, after the M13 release play's TOP
//! FINDING): GOAL M7 promises "score changes" and the blind play hit bricks
//! with no digit on the screen or in the status line. The ROM keeps no score
//! byte anywhere (full 199-byte disassembly: no RAM store, no counter — the
//! brick field is XOR-toggled by the ball), so the TUI derives a live score
//! from the brick field's own pixels and shows it on the status line, like
//! Super Square's `score: N`. Red before the fix: the status line carries no
//! score at all. Driven through a real tmux pane at the item check's size
//! (checks/README.md rule).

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

/// The score line must be readable text with a digit — the item check's
/// `grep -Eq "score[^0-9]*[0-9]"` expressed as an assertion on the capture.
fn score_line(cap: &str) -> Option<String> {
    cap.lines()
        .find(|l| l.contains("score") && l.chars().any(|c| c.is_ascii_digit()))
        .map(str::to_string)
}

#[test]
fn br8kout_status_line_shows_a_live_score() {
    let p = Pane::new(
        "br",
        100,
        40,
        &format!("{BIN} {}; echo APP-EXITED; sleep 60", rom("br8kout.ch8")),
    );
    // The item check captures 3 s after launch; the ball (start y=29, one
    // pixel per frame upward) is inside the brick field (y=2..14) well
    // before then, so a derived score is meaningful by 3 s either way.
    sleep(3000);
    let cap = p.capture();
    let line = score_line(&cap)
        .unwrap_or_else(|| panic!("status line shows no score while br8kout plays:\n{cap}"));
    assert!(
        line.contains("Esc back/quit"),
        "score is not on the status line: {line}"
    );
    // Live, not a frozen constant: the ball keeps XOR-ing brick pixels, so
    // the pane keeps changing and the score stays a readable integer.
    sleep(2000);
    let cap2 = p.capture();
    assert!(
        score_line(&cap2).is_some(),
        "score vanished during play:\n{cap2}"
    );
    assert_ne!(cap, cap2, "screen frozen during play");
}
