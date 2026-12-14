//! M6: SUPER-CHIP scrolling (00CN / 00FB / 00FC).
//!
//! Expected values come from the reference semantics, not from this
//! program's output:
//! - Octo's SuperChip.md: "00CN scroll the display down by 0 to 15
//!   pixels; 00FB scroll right by 4; 00FC scroll left by 4" and "Scroll
//!   instructions do not wrap the display — scrolling down, left or right
//!   leaves blank pixels at the top, right or left of the display,
//!   respectively" (pixels that fall off the far edge are lost).
//! - Timendus' 8-scrolling.8o `scrolling-superchip-lores-full-pixels`
//!   arithmetic: arrow-left drawn at (46,11), scroll-left x6 (-24), then
//!   scroll-right x3 (+12) => x 34..41; arrow-right drawn at (10,11),
//!   scroll-right x3 (+12) => x 22..29; arrow-down drawn at (28,0),
//!   scroll-down 6 => y 6..13; all y-shifted +6 by the final scroll-down.
//!
//! On the pre-fix build all three opcodes decode to the unknown-opcode
//! no-op, so every pixel below stays at its draw position and the tests
//! fail.

use chip8_core::{Machine, Settings};

/// Draw a pixel at (0,0) and (0,31), then 00C4 (scroll down 4):
/// (0,0) -> (0,4); (0,31) falls off the bottom (no wrap: it must NOT
/// reappear at (0,3)); the top 4 rows are blank.
const ROM_DOWN: &[u8] = &[
    0x60, 0x00, // V0 = 0 (x)
    0x61, 0x00, // V1 = 0 (y)
    0xA2, 0x10, // I = 0x210 (sprite)
    0xD0, 0x11, // draw 1 row at (0, 0)
    0x61, 0x1F, // V1 = 31
    0xD0, 0x11, // draw 1 row at (0, 31)
    0x00, 0xC4, // scroll down 4
    0x12, 0x0E, // jump 0x20E (self)
    0x80, // sprite: 1 lit pixel
];

/// Draw at (0,0), then 00FB (scroll right 4): pixel lands at (4,0) and
/// the left 4 columns are blank — (0,0) and (3,0) dark.
const ROM_RIGHT: &[u8] = &[
    0x60, 0x00, // V0 = 0
    0x61, 0x00, // V1 = 0
    0xA2, 0x0C, // I = 0x20C (sprite)
    0xD0, 0x11, // draw at (0, 0)
    0x00, 0xFB, // scroll right 4
    0x12, 0x0A, // jump 0x20A (self)
    0x80, // sprite
];

/// Draw at (2,0), (7,0) and (63,0), then 00FC (scroll left 4): (7,0) ->
/// (3,0), (63,0) -> (59,0); (2,0) falls off the left edge and must NOT
/// wrap to (62,0); the right 4 columns (60..63) are blank.
const ROM_LEFT: &[u8] = &[
    0x60, 0x02, // V0 = 2
    0x61, 0x00, // V1 = 0
    0xA2, 0x14, // I = 0x214 (sprite)
    0xD0, 0x11, // draw at (2, 0)
    0x60, 0x07, // V0 = 7
    0xD0, 0x11, // draw at (7, 0)
    0x60, 0x3F, // V0 = 63
    0xD0, 0x11, // draw at (63, 0)
    0x00, 0xFC, // scroll left 4
    0x12, 0x12, // jump 0x212 (self)
    0x80, // sprite
];

/// The ROM's own lores-modern sequence, sprites verbatim from
/// 8-scrolling.8o's `scrolling-arrow-left/right/down` data:
/// left arrow (46,11) -24 +12 => (34,17); right arrow (10,11) +12 =>
/// (22,17); down arrow (28,0) +6 => (28,6).
const ARROW_L: &[u8] = &[0xFF, 0xE7, 0xCF, 0x81, 0x81, 0xCF, 0xE7, 0xFF];
const ARROW_R: &[u8] = &[0xFF, 0xE7, 0xF3, 0x81, 0x81, 0xF3, 0xE7, 0xFF];
const ARROW_D: &[u8] = &[0xFF, 0xE7, 0xE7, 0xA5, 0x81, 0xC3, 0xE7, 0xFF];

const ROM_GEOMETRY: &[u8] = &[
    0x60, 0x2E, // V0 = 46
    0x61, 0x0B, // V1 = 11
    0xA2, 0x50, // I = 0x250 (arrow-left)
    0xD0, 0x18, // draw 8 rows at (46, 11)
    0x00, 0xFC, // scroll-left  x6
    0x00, 0xFC, 0x00, 0xFC, 0x00, 0xFC, 0x00, 0xFC, 0x00, 0xFC, 0x60, 0x0A, // V0 = 10
    0x61, 0x0B, // V1 = 11
    0xA2, 0x58, // I = 0x258 (arrow-right)
    0xD0, 0x18, // draw at (10, 11)
    0x00, 0xFB, // scroll-right x3
    0x00, 0xFB, 0x00, 0xFB, 0x60, 0x1C, // V0 = 28
    0x61, 0x00, // V1 = 0
    0xA2, 0x60, // I = 0x260 (arrow-down)
    0xD0, 0x18, // draw at (28, 0)
    0x00, 0xC6, // scroll down 6
    0x12, 0x2C, // jump 0x22C (self)
    // 0x22E..0x24F: 34 padding bytes (never executed)
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // 0x22E
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // 0x23A
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // 0x246
    // 0x250: ARROW_L
    0xFF, 0xE7, 0xCF, 0x81, 0x81, 0xCF, 0xE7, 0xFF, // 0x258: ARROW_R
    0xFF, 0xE7, 0xF3, 0x81, 0x81, 0xF3, 0xE7, 0xFF, // 0x260: ARROW_D
    0xFF, 0xE7, 0xE7, 0xA5, 0x81, 0xC3, 0xE7, 0xFF,
];

fn run(rom: &[u8]) -> Machine {
    let mut m = Machine::new(rom, Settings::default()).expect("rom loads");
    let keys = [false; 16];
    for _ in 0..5 {
        m.frame(&keys).expect("no halt");
    }
    m
}

fn lit_count(m: &Machine) -> usize {
    let d = m.display();
    (0..d.width())
        .flat_map(|x| (0..d.height()).map(move |y| (x, y)))
        .filter(|&(x, y)| d.get(x, y))
        .count()
}

#[test]
fn scroll_down_moves_n_pixels_and_does_not_wrap() {
    let m = run(ROM_DOWN);
    let d = m.display();
    assert!(d.get(0, 4), "00C4: (0,0) must move to (0,4)");
    assert!(!d.get(0, 0), "top 4 rows blank after scroll-down");
    assert!(
        !d.get(0, 3),
        "scrolls do not wrap (SuperChip.md): (0,31) must not reappear at (0,3)"
    );
    assert!(
        !d.get(0, 31),
        "(0,31) falls off the bottom: lost, not wrapped"
    );
    assert_eq!(lit_count(&m), 1, "exactly one pixel survives");
}

#[test]
fn scroll_right_shifts_four_and_blanks_the_left_columns() {
    let m = run(ROM_RIGHT);
    let d = m.display();
    assert!(d.get(4, 0), "00FB: (0,0) must move to (4,0)");
    assert!(!d.get(0, 0), "left 4 columns blank after scroll-right");
    assert!(!d.get(3, 0), "(3,0) still inside the blank band");
    assert_eq!(lit_count(&m), 1, "exactly one pixel survives");
}

#[test]
fn scroll_left_shifts_four_and_blanks_the_right_columns() {
    let m = run(ROM_LEFT);
    let d = m.display();
    assert!(d.get(3, 0), "00FC: (7,0) must move to (3,0)");
    assert!(d.get(59, 0), "00FC: (63,0) must move to (59,0)");
    assert!(
        !d.get(62, 0),
        "scrolls do not wrap (SuperChip.md): (2,0) must not reappear at (62,0)"
    );
    assert!(!d.get(7, 0), "(7,0) vacated");
    assert!(!d.get(63, 0), "(63,0) vacated (moved to 59)");
    assert!(!d.get(60, 0), "right 4 columns blank after scroll-left");
    assert_eq!(
        lit_count(&m),
        2,
        "two pixels survive; (2,0) fell off the left edge"
    );
}

#[test]
fn rom_lores_sequence_lands_each_arrow_at_its_computed_position() {
    let m = run(ROM_GEOMETRY);
    let d = m.display();
    let (w, h) = (d.width(), d.height());
    let mut want = vec![false; w * h];
    let place = |want: &mut Vec<bool>, sx: usize, sy: usize, sprite: &[u8]| {
        for (row, byte) in sprite.iter().enumerate() {
            for col in 0..8 {
                if byte & (0x80 >> col) != 0 {
                    want[(sy + row) * w + sx + col] = true;
                }
            }
        }
    };
    // 46 - 24 + 12 = 34; 10 + 12 = 22; both y 11 + 6 = 17; down y 0 + 6 = 6.
    place(&mut want, 34, 17, ARROW_L);
    place(&mut want, 22, 17, ARROW_R);
    place(&mut want, 28, 6, ARROW_D);
    for y in 0..h {
        for x in 0..w {
            assert_eq!(
                d.get(x, y),
                want[y * w + x],
                "pixel ({x},{y}) differs from the ROM's computed layout"
            );
        }
    }
    assert!(
        !d.get(46, 11) && !d.get(10, 11) && !d.get(28, 0),
        "draw positions vacated by the scrolls"
    );
}
