//! M4 (the MVP): Chicken Scratch plays in colour — the ROM loads as the
//! XO-CHIP platform, the headless screenshot carries the game's palette
//! (GOAL line 25 / programs.json: background #D5A08C, fill #7C4300, fill 2 /
//! blend #FD8100), the howto keys (6 starts, 5 7 8 9 move = E, W A S D)
//! start and move it at 128x64, and the ROM list shows it as XO-CHIP.
//!
//! Expected values come from GOAL.md line 25, chip8Archive's programs.json
//! (checks/expected/programs.json) and the ROM's own size (17024 bytes —
//! the old 4 KB machine rejects it), never from this program's output. PPM
//! pixels are read back with a local P6-spec byte reader, independent of
//! headless.rs's writer.

use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
}

fn tmp() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.xo4-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn rom(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../roms")
        .join(name)
}

/// GOAL line 25 / programs.json "chickenScratch": the game's four colours.
const BG: [u8; 3] = [0xD5, 0xA0, 0x8C];
const FILL: [u8; 3] = [0x7C, 0x43, 0x00];
const FILL2: [u8; 3] = [0xFD, 0x81, 0x00];

/// Read a 128x64 P6 PPM into RGB triples; the header is exactly
/// "P6\n128 64\n255\n" (14 bytes) as headless mode writes it.
fn load_ppm(path: &Path) -> Vec<[u8; 3]> {
    let bytes = std::fs::read(path).unwrap();
    assert!(
        bytes.starts_with(b"P6\n128 64\n255\n"),
        "PPM header wrong (want 128 64 hires): {:?}",
        &bytes[..14.min(bytes.len())]
    );
    let px = &bytes[14..];
    assert!(
        px.len() >= 128 * 64 * 3,
        "PPM has {} pixel bytes, want {}",
        px.len(),
        128 * 64 * 3
    );
    px.as_chunks()
        .0
        .iter()
        .map(|c: &[u8; 3]| [c[0], c[1], c[2]])
        .collect()
}

fn distinct(pixels: &[[u8; 3]]) -> Vec<[u8; 3]> {
    let mut cols: Vec<[u8; 3]> = Vec::new();
    for px in pixels {
        if !cols.contains(px) {
            cols.push(*px);
        }
    }
    cols
}

/// The title screen: hires 128x64, on the card palette (the promo card's
/// pink banner colour #F0BFC1 is the one extra checks/xo4.sh allows).
#[test]
fn title_screen_is_128x64_in_the_card_palette() {
    let shot = tmp().join("title.ppm");
    let out = bin()
        .args(["--headless", "--frames", "60"])
        .arg("--screenshot")
        .arg(&shot)
        .arg(rom("chickenScratch.ch8"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "chickenScratch.ch8 must load and run as its own XO-CHIP profile: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let pixels = load_ppm(&shot);
    let cols = distinct(&pixels);
    let allowed = [BG, FILL, FILL2, [0xF0, 0xBF, 0xC1]];
    for c in &cols {
        assert!(
            allowed.contains(c),
            "title colour {c:?} is not the card palette {allowed:?}"
        );
    }
    assert!(
        cols.contains(&BG),
        "the title background must be #D5A08C: {cols:?}"
    );
}

/// The howto keys (programs.json: "Key 6 starts it. Keys 5 7 8 9 move the
/// chicken") start the game and move it: the screen changes and stays in the
/// gameplay palette with background + fill present (no pink banner left).
#[test]
fn keys_start_and_move_the_chicken_in_the_game_palette() {
    let keys = tmp().join("play.keys");
    std::fs::write(
        &keys,
        "10 6 press\n100 6 release\n130 5 press\n160 5 release\n200 7 press\n\
         230 7 release\n270 8 press\n300 8 release\n340 9 press\n370 9 release\n",
    )
    .unwrap();
    let shot = tmp().join("play.ppm");
    let out = bin()
        .args(["--headless", "--frames", "1800"])
        .arg("--keys")
        .arg(&keys)
        .arg("--screenshot")
        .arg(&shot)
        .arg(rom("chickenScratch.ch8"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "play run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let title = load_ppm(&tmp().join("title.ppm"));
    let pixels = load_ppm(&shot);
    assert_ne!(
        pixels, title,
        "key 6 / 5 7 8 9 did not start or move the chicken (screen unchanged)"
    );
    let cols = distinct(&pixels);
    for c in &cols {
        assert!(
            *c == BG || *c == FILL || *c == FILL2,
            "gameplay colour {c:?} is not the game palette"
        );
    }
    assert!(
        cols.contains(&BG) && cols.contains(&FILL),
        "gameplay must show background #D5A08C and fill #7C4300: {cols:?}"
    );
}

/// The ROM list shows Chicken Scratch as platform XO-CHIP (tmux, explicit
/// size — checks/README.md rule).
#[test]
fn rom_list_shows_chicken_scratch_as_xochip() {
    let name = format!("q8-xo4-list-{}", std::process::id());
    let kill = |name: &str| {
        let _ = Command::new("tmux")
            .args(["kill-session", "-t", name])
            .status();
    };
    kill(&name);
    let st = Command::new("tmux")
        .args([
            "new-session",
            "-d",
            "-s",
            &name,
            "-x",
            "100",
            "-y",
            "40",
            &format!(
                "{}; echo APP-EXITED; sleep 60",
                env!("CARGO_BIN_EXE_chip8-cli")
            ),
        ])
        .status()
        .expect("tmux available");
    assert!(st.success(), "tmux new-session failed");
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let cap = Command::new("tmux")
        .args(["capture-pane", "-p", "-t", &name])
        .output()
        .unwrap();
    kill(&name);
    assert!(cap.status.success(), "tmux capture-pane failed");
    let text = String::from_utf8_lossy(&cap.stdout).to_lowercase();
    assert!(
        !text.contains("app-exited"),
        "the no-args list exited instead of showing the ROM list"
    );
    assert!(
        text.contains("chicken scratch"),
        "ROM list does not show Chicken Scratch"
    );
    assert!(
        text.contains("xo-chip") || text.contains("xochip"),
        "ROM list does not show an XO-CHIP platform"
    );
}
