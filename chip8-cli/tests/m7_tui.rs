//! M7 Br8kout-plays tests: the br8kout profile carries GOAL's options
//! (7 instructions per frame, shift VY — GOAL.md "Br8kout (SharpenedSpoon):
//! 7 instructions per frame. shift VY, I advances, wrap"; programs.json
//! shiftQuirks false = shift VY into VX), and the TUI paces the machine at
//! 60 Hz. Red before M7: for_rom("br8kout.ch8") returns default Settings
//! (shift_vy false), and the TUI loop steps the machine every iteration
//! (~5000 Hz), so the brick field cycles — measured top-region char counts
//! 241,199,299,265,246 at 1 s intervals (resets + rapid brick loss, |Δ| up
//! to 100/s) instead of the slow shrink a 60 Hz game shows.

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

/// Lit half-block chars in the top 8 picture rows (the brick field), as the
/// M7 check's `h` does.
fn top_count(cap: &str) -> usize {
    let rows: Vec<&str> = cap
        .lines()
        .filter(|l| l.chars().any(|c| "▀▄█".contains(c)))
        .collect();
    rows.iter()
        .take(8)
        .map(|l| l.chars().filter(|c| "▀▄█".contains(*c)).count())
        .sum()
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
fn br8kout_profile_is_7_instr_frame_with_shift_vy() {
    let p = chip8_cli::profile::for_rom("br8kout.ch8");
    assert_eq!(
        p.instrs_per_frame, 7,
        "GOAL: br8kout runs at 7 instructions per frame"
    );
    assert!(
        p.settings().shift_vy,
        "GOAL br8kout options: shiftQuirks false = shift VY into VX (shift_vy true)"
    );
}

#[test]
fn brick_field_shrinks_slowly_at_60hz_not_cycling() {
    let p = Pane::new(
        "m7pace",
        100,
        40,
        &format!("{} {}; echo APP-EXITED; sleep 60", BIN, rom("br8kout.ch8")),
    );
    sleep(2000);
    let t0 = top_count(&p.capture());
    sleep(1000);
    let t1 = top_count(&p.capture());
    sleep(1000);
    let t2 = top_count(&p.capture());
    // At 60 Hz the field only loses bricks slowly (one 6-char brick per few
    // seconds; ball motion adds at most a couple of chars): |Δ| <= 12 per
    // second. An unpaced loop (~5000 Hz) resets the field and chews bricks
    // in sub-second cycles — measured |Δ| 19..100 on the old build.
    assert!(
        (t1 as i64 - t0 as i64).abs() <= 12 && (t2 as i64 - t1 as i64).abs() <= 12,
        "brick field moved {t0}->{t1}->{t2}: the machine is not paced at \
         60 Hz (7 instr/frame); GOAL paces br8kout so the field shrinks \
         slowly, not cycles"
    );
}
