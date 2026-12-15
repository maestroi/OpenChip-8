//! M1 walking-skeleton tests for chip8-core, with expected values from the
//! documented Cowgod CHIP-8 font set (ref: chip8-doc / Cowgod spec, font at 0x50).

use chip8_core::keys::Keys;
use chip8_core::machine::Machine;
use chip8_core::memory::{FONTSTART, FONT_SET, ROMSTART};
use chip8_core::Settings;

/// 60 00 / 61 00 / 62 05 / A0 50 / D0 15 : draw font glyph 0 (5 rows) at (0,0).
const FONT_DRAW: [u8; 10] = [0x60, 0x00, 0x61, 0x00, 0x62, 0x05, 0xA0, 0x50, 0xD0, 0x15];
/// FONT_DRAW followed by 00 E0 : clear screen.
const FONT_DRAW_CLEAR: [u8; 12] = [
    0x60, 0x00, 0x61, 0x00, 0x62, 0x05, 0xA0, 0x50, 0xD0, 0x15, 0x00, 0xE0,
];

fn machine(rom: &[u8]) -> Machine {
    Machine::new(rom, Settings::default()).expect("rom fits")
}

#[test]
fn font_set_is_documented_cowgod_table() {
    // Glyph 0 = F0 90 90 80 F0, glyph 1 = 20 60 20 20 70 (Cowgod spec).
    assert_eq!(&FONT_SET[0..5], &[0xF0, 0x90, 0x90, 0x80, 0xF0]);
    assert_eq!(&FONT_SET[5..10], &[0x20, 0x60, 0x20, 0x20, 0x70]);
    assert_eq!(&FONT_SET[75..80], &[0xF0, 0x80, 0xF0, 0x80, 0x80]);
    let m = machine(&[]);
    assert_eq!(m.mem.read(FONTSTART), 0xF0);
    assert_eq!(m.mem.read(FONTSTART + 4), 0xF0);
}

#[test]
fn rom_lands_at_0x200_and_pc_starts_there() {
    let rom = [0x12, 0x34, 0x56, 0x78];
    let m = machine(&rom);
    assert_eq!(m.mem.read(ROMSTART), 0x12);
    assert_eq!(m.mem.read(ROMSTART + 3), 0x78);
    assert_eq!(m.cpu.pc, ROMSTART);
}

#[test]
fn draw_font_glyph_sets_exact_pixels() {
    let mut m = machine(&FONT_DRAW);
    m.frame(&[false; 16]).unwrap();
    let d = m.display();
    // Glyph 0 row 0 = 0xF0 -> x 0..3 on, x 4..7 off. Row 1 = 0x90 -> x 0,3 on.
    assert!(d.get(0, 0) && d.get(1, 0) && d.get(2, 0) && d.get(3, 0));
    assert!(!d.get(4, 0));
    assert!(d.get(0, 1) && !d.get(1, 1) && !d.get(2, 1) && d.get(3, 1));
    assert!(!d.get(0, 5)); // only 5 rows drawn
                           // Nothing else lit on an empty screen.
    assert!(!d.get(63, 31));
}

#[test]
fn cls_clears_drawn_pixels() {
    let mut m = machine(&FONT_DRAW_CLEAR);
    m.frame(&[false; 16]).unwrap();
    let d = m.display();
    for y in 0..d.height() {
        for x in 0..d.width() {
            assert!(!d.get(x, y), "pixel ({x},{y}) survived 00E0");
        }
    }
}

#[test]
fn display_is_64x32_lores() {
    let m = machine(&[]);
    assert_eq!((m.display().width(), m.display().height()), (64, 32));
}

#[test]
fn keys_track_press_release_and_auto_release() {
    let mut keys = Keys::new();
    keys.press(5, 1000);
    assert!(keys.is_pressed(5));
    assert_eq!(keys.auto_release(1100), {
        let mut a = [false; 16];
        a[5] = true;
        a
    });
    assert!(!keys.auto_release(1151)[5]); // >= 150 ms held
    keys.release(5);
    assert!(!keys.is_pressed(5));
}
