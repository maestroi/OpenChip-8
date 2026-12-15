//! M1 walking skeleton (XO-CHIP goal): `--platform xochip` is accepted and
//! runs end to end through every module — main.rs parses and validates it,
//! profile.rs maps it to the GOAL unknown-ROM profile (1000 instructions per
//! frame, XO-CHIP quirk set), chip8-core runs the ROM with those settings,
//! headless.rs writes the screenshot in the GOAL grey palette.
//!
//! Expected values come from GOAL.md line 27 (unknown XO-CHIP ROMs: 1000
//! instructions per frame; grey palette — background black, plane 1 light
//! grey, plane 2 dark grey, both white) and GOAL line 23 (XO-CHIP behaviour =
//! 8XY6/8XYE shift VY into VX; VF left alone, I advances, no draw wait, edge
//! sprites wrap, BNNN = NNN + V0 — the default quirk set with shift_vy).
//! Never from this program's own output. PPM pixels are read back with a
//! local P6-spec byte reader, independent of headless.rs's writer.

use std::path::{Path, PathBuf};
use std::process::Command;

use chip8_cli::profile;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
}

fn tmp() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.xo1-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn rom(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../roms")
        .join(name)
}

/// GOAL line 27's four palette roles. The exact greys are the implementation's
/// choice (XO-ChipSpecification leaves colours to the implementation); the
/// roles and their order (black < dark < light < white) are GOAL's.
const BLACK: [u8; 3] = [0, 0, 0];
const LIGHT_GREY: [u8; 3] = [170, 170, 170];
const DARK_GREY: [u8; 3] = [85, 85, 85];
const WHITE: [u8; 3] = [255, 255, 255];

/// Read a lores (64x32) P6 PPM into RGB triples; the header is exactly
/// "P6\n64 32\n255\n" (13 bytes) as headless mode writes it.
fn load_ppm(path: &Path) -> Vec<[u8; 3]> {
    let bytes = std::fs::read(path).unwrap();
    assert!(
        bytes.starts_with(b"P6\n64 32\n255\n"),
        "PPM header wrong: {:?}",
        &bytes[..13.min(bytes.len())]
    );
    let px = &bytes[13..];
    assert!(
        px.len() >= 64 * 32 * 3,
        "PPM has {} pixel bytes, want >= {}",
        px.len(),
        64 * 32 * 3
    );
    px.as_chunks()
        .0
        .iter()
        .map(|c: &[u8; 3]| [c[0], c[1], c[2]])
        .collect()
}

/// ACCEPTANCE M1 verbatim: `--platform xochip` headless run of the suite's
/// SOS beep test exits 0 and writes a P6 64x32 PPM with full pixel data.
#[test]
fn xochip_run_is_accepted_and_writes_a_p6_64x32_ppm() {
    let shot = tmp().join("beep.ppm");
    let out = bin()
        .args(["--headless", "--frames", "60", "--platform", "xochip"])
        .arg("--screenshot")
        .arg(&shot)
        .arg(rom("7-beep.ch8"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "--platform xochip must be accepted and exit 0: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    load_ppm(&shot); // header + size asserted here
}

/// profile.rs maps `xochip` to GOAL's unknown-ROM profile: 1000 instructions
/// per frame (GOAL line 27) and the XO-CHIP quirk set (GOAL line 23).
#[test]
fn xochip_maps_to_the_goal_unknown_rom_profile() {
    let p = profile::platform_from_name("xochip")
        .unwrap_or_else(|e| panic!("GOAL line 8: --platform xochip must be accepted: {e}"));
    let prof = profile::for_rom_override("some-unknown-rom.ch8", Some(p));
    assert_eq!(
        prof.instrs_per_frame, 1000,
        "GOAL line 27: unknown XO-CHIP ROMs run at 1000 instructions per frame"
    );
    let s = prof.settings();
    assert!(
        s.shift_vy && !s.load_store_i && !s.draw_wait && !s.clip && !s.or_mask_vf && !s.jump_base,
        "GOAL line 23 XO-CHIP behaviour: shift VY into VX, VF alone, I \
         advances, no draw wait, wrap, BNNN = NNN + V0; got {s:?}"
    );
}

/// An unknown ROM runs grey: every pixel greyscale, at most the four palette
/// colours, non-blank (the IBM logo draws plane 1 -> light grey on black).
#[test]
fn unknown_rom_runs_grey() {
    let shot = tmp().join("logo.ppm");
    let out = bin()
        .args(["--headless", "--frames", "60", "--platform", "xochip"])
        .arg("--screenshot")
        .arg(&shot)
        .arg(rom("2-ibm-logo.ch8"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "xochip run of 2-ibm-logo.ch8 failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let pixels = load_ppm(&shot);
    let mut cols: Vec<[u8; 3]> = Vec::new();
    for px in &pixels {
        assert_eq!(px[0], px[1], "pixel {px:?} is not greyscale");
        assert_eq!(px[1], px[2], "pixel {px:?} is not greyscale");
        if !cols.contains(px) {
            cols.push(*px);
        }
    }
    assert!(
        cols.len() <= 4,
        "more than the four palette colours: {cols:?}"
    );
    for c in &cols {
        assert!(
            *c == BLACK || *c == LIGHT_GREY || *c == DARK_GREY || *c == WHITE,
            "colour {c:?} is not one of the GOAL line 27 palette roles"
        );
    }
    assert!(cols.contains(&BLACK), "background must be black: {cols:?}");
    assert!(
        cols.contains(&LIGHT_GREY),
        "plane-1 drawing (the IBM logo) must show in light grey: {cols:?}"
    );
}

/// A bad platform name: exactly one error line, exit 1 (regression leg —
/// unchanged from the chip8/schip days).
#[test]
fn bad_platform_name_is_one_error_line_and_exit_1() {
    let out = bin()
        .args(["--headless", "--frames", "5", "--platform", "nope"])
        .arg("--screenshot")
        .arg(tmp().join("bad.ppm"))
        .arg(rom("7-beep.ch8"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "bad platform must exit 1");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(err.lines().count(), 1, "one error line, got: {err}");
}
