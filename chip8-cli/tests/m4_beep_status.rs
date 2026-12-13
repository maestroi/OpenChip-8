//! M4 TUI beep-marker test: the status line must show a beep marker while the sound
//! timer runs. roms/7-beep.ch8 beeps an SOS pattern on its own (its sound timer is
//! above zero for roughly half of every ~283-frame cycle, measured), so running the
//! real TUI for a couple of seconds must render the ♪ marker into the status line at
//! least once. The marker is asserted as ♪ specifically: the ROM's own name
//! "7-beep.ch8" already contains the word "beep", so the word alone proves nothing.
//! Red before M4: the status line is "{name} | Esc or q to quit" with no marker.

use std::path::PathBuf;
use std::process::Command;

#[test]
fn status_line_shows_the_beep_marker() {
    let bin = env!("CARGO_BIN_EXE_chip8-cli");
    let rom = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../roms/7-beep.ch8");
    let shell = format!(
        "(sleep 2; printf 'q') | timeout 20 script -qec '{bin} {}' /dev/null",
        rom.display()
    );
    let out = Command::new("sh")
        .arg("-c")
        .arg(&shell)
        .output()
        .expect("run under script");
    assert!(out.status.success(), "session did not exit cleanly");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains('\u{266a}'),
        "no ♪ beep marker in the TUI output ({} bytes captured)",
        out.stdout.len()
    );
}
