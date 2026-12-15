//! M1 TUI row-start test (QA 2026-12-13: tmux 100x40 capture showed picture rows
//! drifting to arbitrary columns because render() ended each row with a bare '\n'
//! and never reset the column). Drive the real binary under a pty via `script`,
//! quit with 'q', and inspect the raw bytes: every newline in the session must be
//! preceded by a carriage return, i.e. every row starts at column 0.

use std::path::PathBuf;
use std::process::Command;

const UPPER_HALF_BLOCK: &[u8] = "\u{2580}".as_bytes();

#[test]
fn every_tui_row_starts_at_column_zero() {
    let bin = env!("CARGO_BIN_EXE_chip8-cli");
    let rom = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../roms/br8kout.ch8");
    let shell = format!(
        "(sleep 1; printf 'q') | timeout 20 script -qec '{bin} {}' /dev/null",
        rom.display()
    );
    let out = Command::new("sh")
        .arg("-c")
        .arg(&shell)
        .output()
        .expect("run under script");
    let bytes = out.stdout;

    // Sanity: the picture actually rendered (half-block chars present) and 'q' quit.
    assert!(
        bytes
            .windows(UPPER_HALF_BLOCK.len())
            .any(|w| w == UPPER_HALF_BLOCK),
        "no half-block picture in capture ({} bytes)",
        bytes.len()
    );
    assert!(out.status.success(), "session did not exit cleanly");

    // Behaviour: every '\n' must be preceded by '\r' (column reset at each row).
    let bare = bytes
        .iter()
        .enumerate()
        .filter(|(i, b)| **b == b'\n' && (*i == 0 || bytes[*i - 1] != b'\r'))
        .count();
    assert_eq!(
        bare, 0,
        "{bare} newline(s) not preceded by carriage return: rows drift right"
    );
}
