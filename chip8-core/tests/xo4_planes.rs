//! M4 tests: XO-CHIP bitplanes — FN01 plane selection, plane-masked
//! clear/sprite/scroll, and the two-planes-per-sprite byte layout with VF
//! from either plane.
//!
//! Expected values from XO-ChipSpecification.md ("Bitplanes"): "plane 1
//! selects only the first drawing plane, plane 2 selects only the second
//! and plane 3 selects both"; "clear, sprite and the various scroll-
//! instructions apply only to the selected drawing plane(s)"; "When a sprite
//! is drawn with both planes selected ... first drawing the specified sprite
//! height to the first plane and then drawing the same number of bytes to
//! the second plane"; "the vf collision flag will be set ... if pixels from
//! either plane are toggled from on to off". Encoding from Octo's reference
//! emulator: plane n = 0xFN01 (n = mask in the X nibble).
//!
//! This file needs the new Display::get_plane API, so on the pre-M4 build it
//! fails to compile — the runtime red-first proof is xo4_xochip.rs.

use chip8_core::{Machine, Settings};

/// FN01 plane 2: a sprite lands on plane 2 only; plane 1 stays blank.
#[test]
fn plane2_draw_leaves_plane1_untouched() {
    // 0x200: V0=5, V1=7; F201 (plane 2); I=0x20C; draw 1 row at (5,7);
    // self-loop. Old build: FN01 is a no-op, the pixel lands on plane 1.
    let rom = [
        0x60, 0x05, // V0 = 5 (x)
        0x61, 0x07, // V1 = 7 (y)
        0xF2, 0x01, // plane 2
        0xA2, 0x0C, // I = 0x20C (sprite)
        0xD0, 0x11, // draw 1 row at (5, 7)
        0x12, 0x0A, // JP 0x20A (self)
        0x80, // sprite: one pixel at (0, 0)
    ];
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(15);
    m.frame(&[false; 16]).unwrap();
    assert!(
        !m.display().get(5, 7),
        "plane 1 must stay blank when only plane 2 is selected"
    );
    assert!(
        m.display().get_plane(1, 5, 7),
        "plane 2 must carry the drawn pixel"
    );
}

/// Plane 3: one sprite consumes 2N bytes (plane 1 rows, then plane 2 rows);
/// redrawing toggles both off and sets VF.
#[test]
fn both_planes_sprite_consumes_two_n_bytes_and_vf_from_either() {
    // 0x208/0x20A: draw the same 2-row sprite twice with plane 3 selected:
    // plane-1 rows at i..i+1 (80 00), plane-2 rows at i+2..i+3 (80 00).
    // First draw lights (0,0) on both planes; the second toggles them off
    // (VF = 1) and both planes end blank.
    let rom = [
        0x60, 0x00, // V0 = 0 (x)
        0x61, 0x00, // V1 = 0 (y)
        0xF3, 0x01, // plane 3 (both)
        0xA2, 0x0E, // I = 0x20E (sprite)
        0xD0, 0x21, // draw 2 rows (4 bytes: 2 per plane)
        0xD0, 0x21, // draw again: every pixel toggles off
        0x12, 0x12, // JP 0x212 (stable self-loop, no redraw)
        0x80, 0x00, // plane 1: row 0 = 0x80, row 1 = 0x00
        0x80, 0x00, // plane 2: row 0 = 0x80, row 1 = 0x00
        0x12, 0x12, // JP 0x212 (self)
    ];
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(15);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(
        m.cpu.v[0xF], 1,
        "VF must be set when pixels of either plane toggle off"
    );
    assert!(
        !m.display().get(0, 0) && !m.display().get_plane(1, 0, 0),
        "both planes must end blank after the second draw"
    );
}

/// 00E0 clear acts only on the selected planes.
#[test]
fn clear_only_touches_the_selected_planes() {
    // Draw at (0,0) on plane 1 (default mask), select plane 2, clear: the
    // plane-1 pixel survives.
    let rom = [
        0x60, 0x00, // V0 = 0
        0x61, 0x00, // V1 = 0
        0xA2, 0x0C, // I = 0x20C (sprite)
        0xD0, 0x11, // draw 1 row at (0, 0) on plane 1
        0xF2, 0x01, // plane 2
        0x00, 0xE0, // clear (plane 2 only)
        0x80, // sprite at 0x20C
        0x00, // pad
        0x12, 0x0E, // JP 0x20E (self, past the sprite)
    ];
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(15);
    m.frame(&[false; 16]).unwrap();
    assert!(
        m.display().get(0, 0),
        "clear with plane 2 selected must not touch plane 1"
    );
    assert!(
        !m.display().get_plane(1, 0, 0),
        "plane 2 was selected, so it is the one cleared (it was blank)"
    );
}

/// Scrolls act only on the selected planes.
#[test]
fn scroll_only_moves_the_selected_planes() {
    // Draw (0,0) on plane 1, then (0,5) on plane 2, then scroll up 1 with
    // plane 2 selected: the plane-2 pixel moves to (0,4); plane 1 stays.
    let rom = [
        0x60, 0x00, // V0 = 0 (x)
        0x61, 0x00, // V1 = 0 (y)
        0xA2, 0x12, // I = 0x212 (sprite)
        0xD0, 0x11, // draw (0, 0) on plane 1
        0x61, 0x05, // V1 = 5
        0xF2, 0x01, // plane 2
        0xD0, 0x11, // draw (0, 5) on plane 2
        0x00, 0xD1, // scroll up 1 (plane 2 only)
        0x12, 0x14, // JP 0x214 (self, past the sprite)
        0x80, // sprite at 0x212
        0x00, // pad at 0x213
        0x12, 0x14, // JP 0x214 (loop back)
    ];
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(15);
    m.frame(&[false; 16]).unwrap();
    assert!(
        m.display().get(0, 0),
        "scroll with plane 2 selected must not touch plane 1"
    );
    assert!(
        m.display().get_plane(1, 0, 4),
        "the plane-2 pixel must scroll up by 1 (y 5 -> 4)"
    );
    assert!(
        !m.display().get_plane(1, 0, 5),
        "the plane-2 pixel must leave y 5"
    );
}
