//! M11 no-flicker test (QA reopen, b90e680): the picture must overwrite rows
//! in place — at most one full-screen clear (\e[2J) on entry, none per frame.
//! Captures ~2 s of raw pty output of a running game via `script` (tmux
//! capture-pane cannot see escape codes) with stdin held open by `(sleep 3)`
//! so the app does not EOF-quit and the count is not vacuous.
//! Red on the pre-fix build: render() pushed \e[2J every ~60 Hz pass (~119
//! clears in 2 s per the QA report); green once clears happen only on entry.
//! The capture path uses std::env::temp_dir(): the CI runner has no
//! /tmp/opencode (a local convention), so `script` could not open the file
//! there and the capture came out empty (CI run 49110515874).

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_chip8-cli");

#[test]
fn game_run_clears_screen_at_most_once_no_per_frame_flicker() {
    let rom = format!("{}/../roms/br8kout.ch8", env!("CARGO_MANIFEST_DIR"));
    let out = std::env::temp_dir().join("q8-flicker-test.txt");
    let _ = std::fs::remove_file(&out);
    // timeout 2 kills script at 2 s (exit 124) — that is expected.
    let _ = Command::new("sh")
        .arg("-c")
        .arg(format!(
            "(sleep 3) | timeout 2 script -q -c '{BIN} {rom}' {} >/dev/null 2>&1",
            out.display()
        ))
        .status();
    let raw = std::fs::read(&out).unwrap_or_default();
    // The run must really have drawn a picture, else the count is vacuous.
    assert!(
        raw.windows(3)
            .any(|w| w == [0xe2, 0x96, 0x80] || w == [0xe2, 0x96, 0x84] || w == [0xe2, 0x96, 0x88]),
        "no half-block picture in the capture — app did not render"
    );
    let pat = [0x1b, b'[', b'2', b'J'];
    let clears = raw.windows(4).filter(|w| *w == pat).count();
    assert!(
        clears <= 1,
        "per-frame full-screen clear (flicker): {clears} \\e[2J in 2 s, want <= 1 (one on entry)"
    );
}
