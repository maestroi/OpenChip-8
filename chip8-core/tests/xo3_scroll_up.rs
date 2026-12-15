//! M3: XO-CHIP scroll-up (00DN) — the complement of SUPER-CHIP scroll-down.
//!
//! Expected values come from the reference semantics, not from this
//! program's output:
//! - XO-ChipSpecification.md: "`scroll-up n` (`0x00DN`) scroll the
//!   contents of the display up by 0-15 pixels" — a functional complement
//!   to SuperChip8 `scroll-down`, same no-wrap rule (SuperChip.md:
//!   "Scroll instructions do not wrap the display"): pixels that fall off
//!   the top edge are lost and the bottom N rows are left blank.
//! - Timendus' 8-scrolling.8o `scrolling-xochip-lores` arithmetic:
//!   arrow-left drawn at (45,23), scroll-left x6 (-24), scroll-right x3
//!   (+12) => x 33; arrow-right drawn at (10,12), +12 => x 22; every
//!   arrow drawn before the scroll-up 12 then scrolls -12/+6 in y, and
//!   arrow-down drawn at (33,0) only +6. Final positions: L (33,17),
//!   R (22,6), U (22,17), D (33,6) — each fully inside one of the four
//!   boxes the border loops draw (TL x21..30 y5..14, TR x32..41 y5..14,
//!   BL x21..30 y16..25, BR x32..41 y16..25).
//! - `scrolling-xochip-hires` uses scroll-up 12 twice (00DC 00DC = 24)
//!   in 128x64 mode.
//!
//! On the pre-fix build 00D0..00DF decode to the unknown-opcode no-op,
//! so every pixel below stays at its draw position and the tests fail.

use chip8_core::{Machine, Settings};

/// Draw at (0,0) and (0,31), then 00D4 (scroll up 4): (0,31) -> (0,27);
/// (0,0) falls off the top edge and must NOT wrap to (0,28); the top 4
/// rows are blank.
const ROM_UP: &[u8] = &[
    0x60, 0x00, // V0 = 0 (x)
    0x61, 0x00, // V1 = 0 (y)
    0xA2, 0x10, // I = 0x210 (sprite)
    0xD0, 0x11, // draw 1 row at (0, 0)
    0x61, 0x1F, // V1 = 31
    0xD0, 0x11, // draw 1 row at (0, 31)
    0x00, 0xD4, // scroll up 4
    0x12, 0x0E, // jump 0x20E (self)
    0x80, // sprite: 1 lit pixel
];

/// 00D0 (scroll up 0) must not move anything: the pixel stays at (5,7).
const ROM_UP_ZERO: &[u8] = &[
    0x60, 0x05, // V0 = 5
    0x61, 0x07, // V1 = 7
    0xA2, 0x0C, // I = 0x20C (sprite)
    0xD0, 0x11, // draw at (5, 7)
    0x00, 0xD0, // scroll up 0
    0x12, 0x0A, // jump 0x20A (self)
    0x80, // sprite
];

/// Hires (00FF, 128x64): draw at (0,63) and (0,20), then the ROM's
/// 00DC 00DC (scroll up 12 twice = 24): (0,63) -> (0,51) -> (0,39);
/// (0,20) -> (0,8) -> falls off the top (lost). Top 24 rows blank.
const ROM_HIRES_UP: &[u8] = &[
    0x00, 0xFF, // hires mode (clears)
    0x60, 0x00, // V0 = 0
    0x61, 0x3F, // V1 = 63
    0xA2, 0x14, // I = 0x214 (sprite)
    0xD0, 0x11, // draw at (0, 63)
    0x61, 0x14, // V1 = 20
    0xD0, 0x11, // draw at (0, 20)
    0x00, 0xDC, // scroll up 12
    0x00, 0xDC, // scroll up 12
    0x12, 0x12, // jump 0x212 (self)
    0x80, // sprite: 1 lit pixel
];

/// The ROM's own XO-lores sequence, sprites verbatim from 8-scrolling.8o's
/// `scrolling-arrow-left/right/up/down` data: left arrow (45,23) -24 +12
/// => x 33; right arrow (10,12) +12 => x 22; up arrow (22,23); down arrow
/// (33,0). Shared y-shift -12+6 = -6 for everything drawn before the
/// scroll-up, so final: L (33,17), R (22,6), U (22,17), D (33,6).
const ARROW_L: &[u8] = &[0xFF, 0xE7, 0xCF, 0x81, 0x81, 0xCF, 0xE7, 0xFF];
const ARROW_R: &[u8] = &[0xFF, 0xE7, 0xF3, 0x81, 0x81, 0xF3, 0xE7, 0xFF];
const ARROW_U: &[u8] = &[0xFF, 0xE7, 0xC3, 0x81, 0xA5, 0xE7, 0xE7, 0xFF];
const ARROW_D: &[u8] = &[0xFF, 0xE7, 0xE7, 0xA5, 0x81, 0xC3, 0xE7, 0xFF];

const ROM_GEOMETRY: &[u8] = &[
    0x60, 0x2D, // V0 = 45
    0x61, 0x17, // V1 = 23
    0xA2, 0x50, // I = 0x250 (arrow-left)
    0xD0, 0x18, // draw 8 rows at (45, 23)
    0x00, 0xFC, // scroll-left  x6
    0x00, 0xFC, 0x00, 0xFC, 0x00, 0xFC, 0x00, 0xFC, 0x00, 0xFC, 0x60, 0x0A, // V0 = 10
    0x61, 0x0C, // V1 = 12
    0xA2, 0x58, // I = 0x258 (arrow-right)
    0xD0, 0x18, // draw at (10, 12)
    0x00, 0xFB, // scroll-right  x3
    0x00, 0xFB, 0x00, 0xFB, 0x60, 0x16, // V0 = 22
    0x61, 0x17, // V1 = 23
    0xA2, 0x60, // I = 0x260 (arrow-up)
    0xD0, 0x18, // draw at (22, 23)
    0x00, 0xDC, // scroll up 12  <- the M3 opcode
    0x60, 0x21, // V0 = 33
    0x61, 0x00, // V1 = 0
    0xA2, 0x68, // I = 0x268 (arrow-down)
    0xD0, 0x18, // draw at (33, 0)
    0x00, 0xC6, // scroll down 6
    0x12, 0x36, // jump 0x236 (self)
    // 0x238..0x24F: 24 padding bytes (never executed)
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // 0x238
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // 0x244
    // 0x250: ARROW_L
    0xFF, 0xE7, 0xCF, 0x81, 0x81, 0xCF, 0xE7, 0xFF, // 0x258: ARROW_R
    0xFF, 0xE7, 0xF3, 0x81, 0x81, 0xF3, 0xE7, 0xFF, // 0x260: ARROW_U
    0xFF, 0xE7, 0xC3, 0x81, 0xA5, 0xE7, 0xE7, 0xFF, // 0x268: ARROW_D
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
fn scroll_up_moves_n_pixels_and_does_not_wrap() {
    let m = run(ROM_UP);
    let d = m.display();
    assert!(d.get(0, 27), "00D4: (0,31) must move to (0,27)");
    assert!(!d.get(0, 31), "(0,31) vacated (moved to 27)");
    assert!(
        !d.get(0, 28),
        "scrolls do not wrap (SuperChip.md no-wrap rule): (0,0) must not reappear at (0,28)"
    );
    assert!(
        !d.get(0, 0),
        "(0,0) falls off the top edge: lost, not wrapped"
    );
    assert_eq!(lit_count(&m), 1, "exactly one pixel survives");
}

#[test]
fn scroll_up_zero_is_a_no_op() {
    let m = run(ROM_UP_ZERO);
    let d = m.display();
    assert!(d.get(5, 7), "00D0 must scroll by 0 pixels");
    assert_eq!(lit_count(&m), 1, "the pixel never moves");
}

#[test]
fn scroll_up_twelve_in_hires_moves_24_and_blanks_the_top() {
    let m = run(ROM_HIRES_UP);
    let d = m.display();
    assert_eq!(d.width(), 128);
    assert_eq!(d.height(), 64);
    assert!(d.get(0, 39), "00DC 00DC: (0,63) must end at (0,39)");
    assert!(
        !d.get(0, 8),
        "(0,20) -> (0,8) -> falls off the top on the second scroll: lost"
    );
    for y in 0..24 {
        assert!(!d.get(0, y), "top 24 rows blank after two scroll-ups of 12");
    }
    assert_eq!(lit_count(&m), 1, "exactly one pixel survives");
}

#[test]
fn rom_xo_lores_sequence_lands_each_arrow_at_its_computed_position() {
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
    // 45 - 24 + 12 = 33; 10 + 12 = 22; y: -12 + 6 = -6 for the first three
    // arrows, down arrow drawn last: 0 + 6 = 6.
    place(&mut want, 33, 17, ARROW_L);
    place(&mut want, 22, 6, ARROW_R);
    place(&mut want, 22, 17, ARROW_U);
    place(&mut want, 33, 6, ARROW_D);
    for y in 0..h {
        for x in 0..w {
            assert_eq!(
                d.get(x, y),
                want[y * w + x],
                "pixel ({x},{y}) differs from the ROM's computed layout"
            );
        }
    }
    // M3's semantic criterion: every arrow fully inside its box
    // (TL x21..30 y5..14, TR x32..41 y5..14, BL x21..30 y16..25,
    // BR x32..41 y16..25).
    let inside = |(x0, y0): (usize, usize), (bx0, by0, bx1, by1): (usize, usize, usize, usize)| {
        x0 >= bx0 && x0 + 7 <= bx1 && y0 >= by0 && y0 + 7 <= by1
    };
    assert!(inside((22, 6), (21, 5, 30, 14)), "right arrow in TL box");
    assert!(inside((33, 6), (32, 5, 41, 14)), "down arrow in TR box");
    assert!(inside((22, 17), (21, 16, 30, 25)), "up arrow in BL box");
    assert!(inside((33, 17), (32, 16, 41, 25)), "left arrow in BR box");
}
