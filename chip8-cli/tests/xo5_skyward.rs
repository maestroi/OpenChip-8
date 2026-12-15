//! M5: Skyward plays in colour — roms/skyward.ch8 (chip8Archive, CC0) runs as
//! XO-CHIP with its programs.json options (checks/expected/programs.json
//! "skyward": platform xochip, tickrate 1000, loadStoreQuirks true = FX55/FX65
//! leave I unchanged, shiftQuirks false = shift VY into VX, clip/vfOrder/jump
//! quirks false, colours background #121212, fill #4B636F, fill2/blend
//! #AF2D3D), the headless screen is 128x64 in exactly those colours, and the
//! howto keys (1 starts, 5 7 8 9 = W A S D move) change the screen — the legs
//! checks/xo5.sh gates, asserted in-crate against the published options.
//!
//! Expected values come from programs.json / the chip8Archive ROM, never from
//! this program's own output. PPM pixels are read back with a local P6-spec
//! byte reader, independent of headless.rs's writer.

use std::path::{Path, PathBuf};
use std::process::Command;

use chip8_cli::profile;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
}

fn tmp() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.xo5-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn rom_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/skyward.ch8")
}

/// programs.json "skyward".options colours.
const BG: [u8; 3] = [0x12, 0x12, 0x12];
const FILL: [u8; 3] = [0x4B, 0x63, 0x6F];
const FILL2: [u8; 3] = [0xAF, 0x2D, 0x3D];
const BLEND: [u8; 3] = [0xAF, 0x2D, 0x3D];

#[test]
fn skyward_rom_is_the_archive_rom() {
    let bytes = std::fs::read(rom_path())
        .unwrap_or_else(|e| panic!("roms/skyward.ch8 missing (M5 adds it): {e}"));
    // chip8Archive roms/skyward.ch8 (REFERENCES.md URL), sha256
    // 669693fd366ab7772838cc0d1238aa9216aafa1be0cc6fd5584cfaac1fab8aa8.
    assert_eq!(
        bytes.len(),
        55226,
        "chip8Archive skyward.ch8 is 55226 bytes, got {}",
        bytes.len()
    );
}

#[test]
fn skyward_profile_is_the_programs_json_settings() {
    let p = profile::for_rom("skyward.ch8");
    assert_eq!(
        p.platform,
        profile::Platform::Xochip,
        "programs.json platform: xochip"
    );
    assert_eq!(
        p.instrs_per_frame, 1000,
        "programs.json options.tickrate: 1000 instructions per frame"
    );
    let s = p.settings();
    assert!(
        s.load_store_i,
        "loadStoreQuirks true: FX55/FX65 leave I unchanged; got {s:?}"
    );
    assert!(
        s.shift_vy && !s.draw_wait && !s.clip && !s.or_mask_vf && !s.jump_base,
        "every other quirk off (shiftQuirks false = shift VY into VX, VF left \
         alone, no draw wait, wrap, BNNN = NNN + V0); got {s:?}"
    );
    let c = p
        .colors
        .expect("programs.json colours: background/fill/fill2/blend");
    assert_eq!(c.bg, BG, "backgroundColor #121212");
    assert_eq!(c.fill, FILL, "fillColor #4B636F");
    assert_eq!(c.fill2, FILL2, "fillColor2 #AF2D3D");
    assert_eq!(c.blend, BLEND, "blendColor #AF2D3D");
}

/// Parse a P6 PPM (header + RGB triples) with a local byte reader; returns
/// (width, height, pixel set).
fn load_ppm(path: &Path) -> (usize, usize, Vec<[u8; 3]>) {
    let bytes = std::fs::read(path).unwrap();
    // Header: "P6\n<w> <h>\n255\n" — split on whitespace, skip 4 tokens.
    let mut idx = 0;
    let mut toks = 0;
    while toks < 4 {
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        let start = idx;
        while idx < bytes.len() && !bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if idx == start {
            panic!("PPM header malformed at byte {start}");
        }
        toks += 1;
    }
    idx += 1; // the newline after "255"
    let header = String::from_utf8_lossy(&bytes[..idx]).into_owned();
    let mut it = header.split_ascii_whitespace();
    assert_eq!(it.next(), Some("P6"), "PPM magic");
    let w: usize = it.next().expect("width").parse().expect("width");
    let h: usize = it.next().expect("height").parse().expect("height");
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let o = idx + (y * w + x) * 3;
            px.push([bytes[o], bytes[o + 1], bytes[o + 2]]);
        }
    }
    (w, h, px)
}

fn run(frames: u32, keys: Option<&Path>, shot: &Path) -> std::process::Output {
    let mut cmd = bin();
    cmd.args(["--headless", "--frames", &frames.to_string()])
        .args(["--platform", "xochip", "--screenshot"])
        .arg(shot);
    if let Some(k) = keys {
        cmd.args(["--keys", k.to_str().unwrap()]);
    }
    cmd.arg(rom_path());
    cmd.output().unwrap()
}

#[test]
fn skyward_headless_start_and_play_are_in_the_game_palette() {
    let dir = tmp();
    // Start screen: 60 frames, no keys — 128x64 (hires) in the game palette.
    let start = dir.join("start.ppm");
    let out = run(60, None, &start);
    assert!(
        out.status.success(),
        "start run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let (w, h, px) = load_ppm(&start);
    assert_eq!(
        (w, h),
        (128, 64),
        "hires screen (programs.json skyward is XO-CHIP hires)"
    );
    let allowed = [BG, FILL, FILL2, BLEND];
    let cols: Vec<[u8; 3]> = px
        .iter()
        .filter(|c| !allowed.contains(c))
        .cloned()
        .collect();
    assert!(
        cols.is_empty(),
        "start screen off-palette colours: {:?}",
        cols.iter().take(4).collect::<Vec<_>>()
    );

    // Play: the programs.json howto keys (1 starts, 5 7 8 9 = W A S D move)
    // must start the game and move Amy — screen changes, stays in the palette
    // with bg + fill both drawn (checks/xo5.sh's play leg).
    let keys = dir.join("play.keys");
    std::fs::write(
        &keys,
        "10 1 press\n100 1 release\n130 7 press\n160 7 release\n200 9 press\n230 9 release\n270 5 press\n300 5 release\n",
    )
    .unwrap();
    let play = dir.join("play.ppm");
    let out = run(1800, Some(&keys), &play);
    assert!(
        out.status.success(),
        "play run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let (w2, h2, px2) = load_ppm(&play);
    assert_eq!((w2, h2), (128, 64), "play screen stays hires");
    assert_ne!(
        px, px2,
        "key 1 / 7 9 5 did not start or move Amy (screen unchanged)"
    );
    let cols: Vec<[u8; 3]> = px2
        .iter()
        .filter(|c| !allowed.contains(c))
        .cloned()
        .collect();
    assert!(
        cols.is_empty(),
        "play screen off-palette colours: {:?}",
        cols.iter().take(4).collect::<Vec<_>>()
    );
    assert!(px2.contains(&BG), "play screen missing background #121212");
    assert!(px2.contains(&FILL), "play screen missing fill #4B636F");
}

#[test]
fn skyward_is_listed_in_the_tui() {
    // The ROM list (no-args TUI) must show Skyward as a playable entry.
    let shell = format!(
        "(sleep 1; printf 'q') | timeout 20 script -qec '{}' /dev/null",
        env!("CARGO_BIN_EXE_chip8-cli")
    );
    let out = Command::new("sh").arg("-c").arg(&shell).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        text.contains("Skyward"),
        "ROM list does not show Skyward ({} bytes captured)",
        out.stdout.len()
    );
}
