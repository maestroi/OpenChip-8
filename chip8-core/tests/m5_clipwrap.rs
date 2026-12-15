//! M5 prereq rung 4: clip mode wraps the sprite START position. GOAL's
//! settings table (line 29): CHIP-8 (menu 1) "Sprite at the screen edge —
//! clipped (the start position wraps: x mod width, y mod height)". The real
//! 5-quirks.8o wrap sub-test (`.git/openloop-ref/5-quirks.8o` ~line 209):
//! `v0 := 110; v1 := 50; sprite v0 v1 6 # Should draw at 46,18` then four
//! colliding sprites must all hit it, so `v9 != 4 then ERR2` — with the
//! start clipped instead of wrapped the first sprite draws nothing, v9
//! stays 0 and the CLIPPING row reads ERR2 (CHECKS.md quirks-chip8-leg,
//! 24/2048). draw_sprite's `wrap=false` path clipped the start too.
//!
//! Probe ROM (loads at 0x200), two DXYN draws of one 0xFF row:
//!   0x200: A2 10   I = 0x210
//!   0x202: 60 6E   V0 = 110
//!   0x204: 61 32   V1 = 50
//!   0x206: D0 11   draw (V0, V1) n=1   -> start (110, 50)
//!   0x208: 60 3C   V0 = 60
//!   0x20A: 61 00   V1 = 0
//!   0x20C: D0 11   draw (V0, V1) n=1   -> edge sprite at x=60
//!   0x20E: 12 0E   jump 0x20E (sled)
//!   0x210: FF      sprite byte
//!
//! Expected values from GOAL's table + the 5-quirks source ("Should draw
//! at 46,18" = 110 mod 64, 50 mod 32), not from our output:
//! - clip on: start wraps to (46, 18) and the row lights x 46..53; the
//!   edge sprite at x=60 lights 60..63 only — pixels past the edge are
//!   CLIPPED, never wrapped to 0..3.
//! - clip off (wrap mode, untouched): per-pixel wrap gives the same
//!   (46..53, 18) for the first draw, and the edge sprite wraps —
//!   60..63 AND 0..3 both light.

use chip8_core::{Machine, Settings};

const ROM: &[u8] = &[
    0xA2, 0x10, // I = 0x210 (sprite byte)
    0x60, 0x6E, // V0 = 110
    0x61, 0x32, // V1 = 50
    0xD0, 0x11, // draw (V0, V1), 1 row
    0x60, 0x3C, // V0 = 60
    0x61, 0x00, // V1 = 0
    0xD0, 0x11, // draw (V0, V1), 1 row
    0x12, 0x0E, // jump 0x20E (sled)
    0xFF, // sprite data at 0x210
];

fn run(clip: bool) -> Machine {
    let mut m = Machine::new(
        ROM,
        Settings {
            clip,
            ..Settings::default()
        },
    )
    .expect("rom loads");
    m.frame(&[false; 16]).expect("no halt");
    m
}

/// CHIP-8 (menu 1): GOAL line 29 — start wraps (x mod width, y mod height),
/// then out-of-bounds pixels clip. Red on the old code: the start (110, 50)
/// was clipped out of range, so nothing lit at (46..53, 18) and 5-quirks'
/// CLIPPING row read ERR2 (v9 = 0, not 4).
#[test]
fn clip_wraps_start_then_clips_edge() {
    let m = run(true);
    for x in 46..=53 {
        assert!(
            m.display().get(x, 18),
            "start (110,50) must wrap to (46,18) (GOAL line 29)"
        );
    }
    for x in 60..=63 {
        assert!(
            m.display().get(x, 0),
            "edge sprite column {x} is on screen and must draw"
        );
    }
    for x in 0..=3 {
        assert!(
            !m.display().get(x, 0),
            "clip mode must CLIP x 64..67, not wrap them to {x}"
        );
    }
    assert!(
        !m.display().get(0, 18),
        "row 18 must hold only the wrapped sprite x 46..53"
    );
}

/// clip off (wrap mode): untouched — per-pixel wrap. The first draw lands
/// at the same (46..53, 18); the edge sprite wraps around: 60..63 AND
/// 0..3 all light (GOAL: clipQuirks false = sprites wrap around the edges).
#[test]
fn clip_off_wraps_every_pixel() {
    let m = run(false);
    for x in 46..=53 {
        assert!(
            m.display().get(x, 18),
            "wrap mode: (110,50) pixel-wraps to (46,18)"
        );
    }
    for x in 60..=63 {
        assert!(
            m.display().get(x, 0),
            "wrap mode: edge columns 60..63 light"
        );
    }
    for x in 0..=3 {
        assert!(
            m.display().get(x, 0),
            "wrap mode: columns 64..67 wrap to {x} and light"
        );
    }
}
