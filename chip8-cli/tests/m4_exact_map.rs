//! M4 exact-map gate: each of the 16 keyboard keys must light EXACTLY the GOAL
//! hex digit cell of 6-keypad.ch8's Ex9E grid. Expected values come from GOAL.md
//! line 20 (keyboard 1 2 3 4 / Q W E R / A S D F / Z X C V = hex 1 2 3 C /
//! 4 5 6 D / 7 8 9 E / A 0 B F), never from our output: the key->digit table and
//! the row-major grid order are transcribed from GOAL.md, and the 7x6 px cell
//! boxes (x0 in {16,24,32,40}, y0 in {2,9,16,23} on the 64x32 screen) are
//! measured on the reference capture `.git/openloop-ref/keypad-up.png`
//! (12x nearest-neighbour, downscaled /12: the lit cells are the inverted
//! plates). The ROM inverts the pressed key's digit, so the held-vs-baseline
//! pixel diff must be non-empty and confined to the expected cell; a permuted
//! map lights another cell and fails, a dead key lights nothing.
//!
//! Red proof (2026-12-14): swapping q/w in tui.rs `key_index` makes the q leg
//! fail with "lights pixel outside its GOAL cell"; the injective-only m4_keys
//! gate passed on that same permutation.

use std::path::{Path, PathBuf};
use std::process::Command;

const ROM: &str = "../roms/6-keypad.ch8";

/// GOAL.md line 20, transcribed: keyboard key -> hex digit.
const GOAL_MAP: [(char, u8); 16] = [
    ('1', 0x1),
    ('2', 0x2),
    ('3', 0x3),
    ('4', 0xC),
    ('q', 0x4),
    ('w', 0x5),
    ('e', 0x6),
    ('r', 0xD),
    ('a', 0x7),
    ('s', 0x8),
    ('d', 0x9),
    ('f', 0xE),
    ('z', 0xA),
    ('x', 0x0),
    ('c', 0xB),
    ('v', 0xF),
];

/// GOAL.md line 20 grid, row-major: 1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F.
const GRID: [u8; 16] = [1, 2, 3, 0xC, 4, 5, 6, 0xD, 7, 8, 9, 0xE, 0xA, 0x0, 0xB, 0xF];

/// Cell boxes measured on the reference keypad-up.png downscaled 12x.
const COLS: [u32; 4] = [16, 24, 32, 40];
const ROWS: [u32; 4] = [2, 9, 16, 23];
const CELL_W: u32 = 7;
const CELL_H: u32 = 6;

fn tmp() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.m4-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Run the real binary headless on 6-keypad.ch8 with the script, return the
/// 64x32 lit map (luma > 127) of the screenshot.
fn run(script: &str, shot: &str) -> Vec<bool> {
    let keys = tmp().join(format!("{shot}.keys"));
    std::fs::write(&keys, script).unwrap();
    let out = tmp().join(format!("{shot}.ppm"));
    let rom = Path::new(env!("CARGO_MANIFEST_DIR")).join(ROM);
    let output = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args([
            "--headless",
            "--frames",
            "240",
            "--keys",
            keys.to_str().unwrap(),
            "--screenshot",
            out.to_str().unwrap(),
            rom.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "run {shot} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data = std::fs::read(&out).unwrap();
    // P6 header: four whitespace-separated tokens, then raw RGB.
    let mut pos = 0;
    let mut toks = 0;
    while toks < 4 {
        while pos < data.len() && data[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let start = pos;
        while pos < data.len() && !data[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if toks == 0 {
            assert_eq!(&data[start..pos], b"P6");
        }
        toks += 1;
    }
    while pos < data.len() && data[pos].is_ascii_whitespace() {
        pos += 1;
    }
    let px = &data[pos..];
    assert_eq!(px.len(), 64 * 32 * 3, "64x32 PPM expected");
    (0..64 * 32)
        .map(|i| (px[i * 3] as u32 + px[i * 3 + 1] as u32 + px[i * 3 + 2] as u32) > 127 * 3)
        .collect()
}

/// Assert the held frame's diff vs baseline is non-empty and confined to the
/// GOAL cell of `hex` in the reference grid geometry.
fn assert_lights_cell(base: &[bool], held: &[bool], label: &str, hex: u8) {
    let idx = GRID
        .iter()
        .position(|&g| g == hex)
        .unwrap_or_else(|| panic!("hex {hex:#X} not in the GOAL grid"));
    let cx = COLS[idx % 4];
    let cy = ROWS[idx / 4];
    let mut lit = 0;
    for (i, (&b, &h)) in base.iter().zip(held.iter()).enumerate() {
        if b != h {
            let x = (i % 64) as u32;
            let y = (i / 64) as u32;
            assert!(
                x >= cx && x < cx + CELL_W && y >= cy && y < cy + CELL_H,
                "key {label} (GOAL hex {hex:#X}) lights pixel ({x},{y}) outside its cell ({cx},{cy})"
            );
            lit += 1;
        }
    }
    assert!(
        lit > 0,
        "key {label} lit nothing (screen == no-key baseline)"
    );
}

#[test]
fn each_lower_key_lights_its_exact_goal_digit_cell() {
    let base = run("10 1 press\n16 1 release\n", "xm-base");
    for (key, hex) in GOAL_MAP {
        let held = run(
            &format!("10 1 press\n16 1 release\n30 {key} press\n"),
            &format!("xm-{key}"),
        );
        assert_lights_cell(&base, &held, &key.to_string(), hex);
    }
}

#[test]
fn upper_case_keys_light_the_same_cells() {
    // GOAL.md line 20: "lower and upper case".
    let base = run("10 1 press\n16 1 release\n", "xu-base");
    for (key, hex) in GOAL_MAP {
        let up = key.to_ascii_uppercase();
        if up == key {
            continue; // digits have no upper case
        }
        let held = run(
            &format!("10 1 press\n16 1 release\n30 {up} press\n"),
            &format!("xu-{up}"),
        );
        assert_lights_cell(&base, &held, &up.to_string(), hex);
    }
}
