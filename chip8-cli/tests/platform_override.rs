//! M5 prereq rung 1: `--platform` is a validated chip8|schip override wired
//! end to end into the headless machine's Settings (GOAL line 38: `--platform`
//! overrides the per-ROM default; a bad name must error, not be ignored).
//!
//! Expected pixels come from GOAL.md's platform table (8XY1/8XY2/8XY3 set VF
//! to 0 in CHIP-8, leave VF alone in SUPER-CHIP modern) and the documented
//! Cowgod font set (glyph 0 = F0 90 90 80 F0, chip8-core/src/memory.rs),
//! never from this program's own output.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Synthetic probe (opcodes are 16-bit):
///   VF = 7; V0 = 5; V1 = 0x0A; V0 |= V1   (or_mask_vf: VF=0 chip8, untouched schip)
///   V0 = 0 (the OR result is not needed again); I = 0x050 (font glyph 0,
///   first byte 0xF0 = 4 lit columns); D F 0 1 draws it at (VF, 0);
///   00 00 = unknown-opcode no-op sled keeps the screen stable.
const PROBE: [u8; 16] = [
    0x6F, 0x07, 0x60, 0x05, 0x61, 0x0A, 0x80, 0x11, 0x60, 0x00, 0xA0, 0x50, 0xDF, 0x01, 0x00, 0x00,
];

fn tmp_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.m5-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Headless-run the probe ROM (unknown name -> the CHIP-8 15/frame default
/// profile), optionally with `--platform NAME`; returns the process output.
fn run(platform: Option<&str>, shot: &Path) -> std::process::Output {
    let rom = tmp_dir().join("probe.ch8");
    std::fs::write(&rom, PROBE).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_chip8-cli"));
    cmd.args(["--headless", "--frames", "2", "--screenshot"])
        .arg(shot);
    if let Some(p) = platform {
        cmd.args(["--platform", p]);
    }
    cmd.arg(&rom);
    cmd.output().unwrap()
}

/// Pixel (x, y) of the 64x32 P6 PPM headless mode writes (13-byte header).
fn pixel(path: &Path, x: usize, y: usize) -> bool {
    let bytes = std::fs::read(path).unwrap();
    assert!(
        bytes.starts_with(b"P6\n64 32\n255\n"),
        "PPM header wrong: {:?}",
        &bytes[..13.min(bytes.len())]
    );
    bytes[13 + (y * 64 + x) * 3] == 255
}

#[test]
fn bad_platform_name_errors() {
    let out = run(Some("bogus"), &tmp_dir().join("bad.ppm"));
    assert!(
        !out.status.success(),
        "--platform bogus must exit non-zero (not be silently ignored), got {}",
        out.status
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("platform"),
        "stderr must name the bad flag, got: {err}"
    );
}

#[test]
fn platform_overrides_reach_the_framebuffer() {
    let chip8 = tmp_dir().join("chip8.ppm");
    let schip = tmp_dir().join("schip.ppm");
    let default = tmp_dir().join("default.ppm");
    assert!(run(Some("chip8"), &chip8).status.success(), "chip8 run");
    assert!(run(Some("schip"), &schip).status.success(), "schip run");
    assert!(run(None, &default).status.success(), "default run");

    // GOAL table: CHIP-8 (menu 1) sets VF to 0 after 8XY1 -> glyph 0 at x=0;
    // SUPER-CHIP modern leaves VF (7) -> glyph 0 at x=7.
    assert!(pixel(&chip8, 0, 0), "chip8: VF=0 -> pixel (0,0) lit");
    assert!(!pixel(&chip8, 7, 0), "chip8: VF=0 -> pixel (7,0) dark");
    assert!(!pixel(&schip, 0, 0), "schip: VF=7 -> pixel (0,0) dark");
    assert!(pixel(&schip, 7, 0), "schip: VF=7 -> pixel (7,0) lit");

    // The CLI platform wins over the per-ROM default: the probe is an unknown
    // ROM (CHIP-8 15/frame default profile, or_mask_vf off), so an explicit
    // --platform chip8 must change the frame, not just be accepted.
    assert_ne!(
        std::fs::read(&chip8).unwrap(),
        std::fs::read(&default).unwrap(),
        "--platform chip8 must override the per-ROM default profile"
    );
}
