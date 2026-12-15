//! M1 walking-skeleton tests for chip8-cli: headless PPM with exact pixels from the
//! documented font glyph, CLI help/exit-code surface.

use std::path::{Path, PathBuf};
use std::process::Command;

/// 60 00 / 61 00 / 62 05 / A0 50 / D0 15 : draw font glyph 0 (F0 90 90 80 F0) at (0,0).
const FONT_DRAW: [u8; 10] = [0x60, 0x00, 0x61, 0x00, 0x62, 0x05, 0xA0, 0x50, 0xD0, 0x15];
const PPM_HEADER: &[u8] = b"P6\n64 32\n255\n";

fn tmp_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.m1-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_font_rom(name: &str) -> PathBuf {
    let path = tmp_dir().join(name);
    std::fs::write(&path, FONT_DRAW).unwrap();
    path
}

/// Pixel (x,y) of a 64x32 P6 file written by headless mode.
fn pixel(path: &Path, x: usize, y: usize) -> [u8; 3] {
    let bytes = std::fs::read(path).unwrap();
    assert!(
        bytes.starts_with(PPM_HEADER),
        "PPM header wrong: {:?}",
        &bytes[..14.min(bytes.len())]
    );
    let off = PPM_HEADER.len() + (y * 64 + x) * 3;
    [bytes[off], bytes[off + 1], bytes[off + 2]]
}

#[test]
fn headless_screenshot_is_ppm_with_exact_font_pixels() {
    let rom = write_font_rom("font.rom");
    let shot = tmp_dir().join("lib.ppm");
    chip8_cli::run_headless(&rom, 1, None, Some(&shot), None, None).expect("headless run");
    let bytes = std::fs::read(&shot).unwrap();
    assert!(bytes.starts_with(PPM_HEADER));
    assert_eq!(bytes.len(), PPM_HEADER.len() + 64 * 32 * 3);
    // Glyph 0 row 0 = 0xF0, row 1 = 0x90 (Cowgod font set).
    assert_eq!(pixel(&shot, 0, 0), [255, 255, 255]);
    assert_eq!(pixel(&shot, 3, 0), [255, 255, 255]);
    assert_eq!(pixel(&shot, 4, 0), [0, 0, 0]);
    assert_eq!(pixel(&shot, 0, 1), [255, 255, 255]);
    assert_eq!(pixel(&shot, 1, 1), [0, 0, 0]);
    assert_eq!(pixel(&shot, 63, 31), [0, 0, 0]);
}

#[test]
fn headless_bin_writes_the_screenshot_too() {
    let rom = write_font_rom("font2.rom");
    let shot = tmp_dir().join("bin.ppm");
    let status = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args([
            "--headless",
            "--frames",
            "1",
            "--screenshot",
            shot.to_str().unwrap(),
            rom.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(pixel(&shot, 0, 0), [255, 255, 255]);
    assert_eq!(pixel(&shot, 4, 0), [0, 0, 0]);
}

#[test]
fn missing_rom_is_one_error_line_with_exit_1() {
    let missing = tmp_dir().join("nope.ch8");
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .arg(missing.to_str().unwrap())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(err.lines().count(), 1, "stderr must be one line: {err:?}");
}

#[test]
fn help_prints_the_keypad_map() {
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("Z X C V"), "help must show the keypad map");
}
