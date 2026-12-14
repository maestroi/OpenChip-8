//! The loop runs checks via `sh -c` (dash), and dash's `printf '\x1b'` emits
//! the LITERAL text `\x1b` (4 chars), not the ESC byte — the scripted-input
//! convention QuitScanner documented (m1_tui_quit.rs, NOTES 2026-12-13). The
//! M1 done-gate check's script leg is
//! `printf '\x1b' | timeout 20 script -qec "chip8-cli roms/br8kout.ch8" /dev/null`
//! and must exit 0: the TUI main loop (KeyParser) must honour the literal text
//! as a quit request, exactly like QuitScanner. A real ESC byte keeps the
//! GOAL semantics (game view -> list, m1.sh/m11_tui); this leg only covers the
//! scripted literal. Red on the pre-fix build: the app never quits, `script`
//! hits the 20 s timeout (status 124).

use std::path::PathBuf;
use std::process::Command;

const UPPER_HALF_BLOCK: &[u8] = "\u{2580}".as_bytes();

#[test]
fn literal_backslash_x1b_text_quits_the_tui() {
    let bin = env!("CARGO_BIN_EXE_chip8-cli");
    let rom = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../roms/br8kout.ch8");
    // `printf '\\x1b'` under dash emits the literal text \x1b (backslash x 1 b),
    // the same bytes the loop's check pipes in. The 1 s delay lets the game
    // render first, so the leg proves "ran, rendered, quit" — the gate's own
    // leg pipes the text straight in (quit before the first frame) and only
    // asserts the clean exit.
    let shell = format!(
        "(sleep 1; printf '\\\\x1b') | timeout 20 script -qec '{bin} {}' /dev/null",
        rom.display()
    );
    let out = Command::new("sh")
        .arg("-c")
        .arg(&shell)
        .output()
        .expect("run under script");

    // Sanity: the game actually rendered (half-block picture present) before the
    // quit — the leg proves "ran and quit", not "died instantly".
    assert!(
        out.stdout
            .windows(UPPER_HALF_BLOCK.len())
            .any(|w| w == UPPER_HALF_BLOCK),
        "no half-block picture in capture ({} bytes)",
        out.stdout.len()
    );
    assert!(
        out.status.success(),
        "literal \\x1b text did not quit the TUI (status {:?})",
        out.status
    );
}
