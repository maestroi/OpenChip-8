//! M10 tests: SUPER-CHIP DXY0 draws a 16x16 sprite (chip8-doc.md DXY0 row:
//! "When in high res mode show a 16x16 sprite at (VX, VY)"; SuperChip.md:
//! "SuperChip high resolution sprites are 16x16 pixels, stored row-wise in
//! 32 bytes. Each row of the sprite data is a byte for the left half of the
//! row followed by a byte for the right half of the row.").
//!
//! The Binding of COSMAC draws its player, key, chest and game-over sprites
//! with `sprite vx vy 0` (binding.8o draw_player/get_player_sprite,
//! check_key_collision, check_chest_collision, gameover) — with the CHIP-8
//! N=0 convention (0 rows) the player is invisible, so the W/A/S/D walk and
//! F fire legs of checks/m10.sh can never see the screen change.
//!
//! Expected values here come from the SuperChip.md layout (left byte = cols
//! 0..7, right byte = cols 8..15), not from our own output.

use chip8_core::machine::Machine;
use chip8_core::Settings;

/// 16x16 sprite data: row 0 = 0x80,0x01 (pixels col 0 and col 15),
/// rows 1..14 blank, row 15 = 0xFF,0xFF (all 16 cols).
const SPRITE16: [u8; 32] = [
    0x80, 0x01, // row 0: cols 0 and 15
    0, 0, // row 1
    0, 0, // row 2
    0, 0, // row 3
    0, 0, // row 4
    0, 0, // row 5
    0, 0, // row 6
    0, 0, // row 7
    0, 0, // row 8
    0, 0, // row 9
    0, 0, // row 10
    0, 0, // row 11
    0, 0, // row 12
    0, 0, // row 13
    0, 0, // row 14
    0xFF, 0xFF, // row 15: all 16 cols
];

/// Build a ROM: v0 := X, v1 := Y, I := 0x300, D010 (DXY0 with x=v0, y=v1),
/// [second draw], halt; sprite bytes at file offset 0x100 (RAM 0x300).
fn rom(x: u8, y: u8, twice: bool) -> Vec<u8> {
    let mut r = vec![0u8; 0x120];
    r[0x00] = 0x60;
    r[0x01] = x;
    r[0x02] = 0x61;
    r[0x03] = y;
    r[0x04] = 0xA3;
    r[0x05] = 0x00;
    r[0x06] = 0xD0;
    r[0x07] = 0x10;
    if twice {
        r[0x08] = 0xA3;
        r[0x09] = 0x00;
        r[0x0A] = 0xD0;
        r[0x0B] = 0x10;
        r[0x0C] = 0x00;
        r[0x0D] = 0x00;
    } else {
        r[0x08] = 0x00;
        r[0x09] = 0x00;
    }
    r[0x100..0x120].copy_from_slice(&SPRITE16);
    r
}

/// clip:true matches the binding profile (programs.json clipQuirks:true);
/// with x=16..31 and x=56 draws, wrap vs clip only differs in the clip test.
fn machine(rom: &[u8], sprite16: bool) -> Machine {
    Machine::new(
        rom,
        Settings {
            sprite16,
            clip: true,
            ..Settings::default()
        },
    )
    .expect("rom fits")
}

#[test]
fn dxyn0_schip_draws_a_16x16_sprite_left_right_rows() {
    // v0=16, v1=8: row 0 pixel cols 0 and 15 -> (16,8) and (31,8);
    // row 15 (y=23) lights x 16..31.
    let mut m = machine(&rom(16, 8, false), true);
    m.frame(&[false; 16]).unwrap();
    let d = m.display();
    assert!(d.get(16, 8), "row 0 left byte col 0 (16,8) not drawn");
    assert!(d.get(31, 8), "row 0 right byte col 15 (31,8) not drawn");
    assert!(!d.get(20, 8), "row 0 middle pixel drawn (layout bug)");
    for x in 16..32 {
        assert!(d.get(x, 23), "row 15 pixel ({x},23) not drawn");
    }
    assert!(
        !d.get(15, 23) && !d.get(32, 23),
        "row 15 spills past 16 cols"
    );
    let lit = (0..32)
        .flat_map(|y| (0..64).map(move |x| d.get(x, y)))
        .filter(|v| *v)
        .count();
    assert_eq!(lit, 18, "expected exactly 2 + 16 lit pixels");
}

#[test]
fn dxyn0_xor_cancels_on_redraw() {
    // Drawing the same 16x16 sprite twice XORs it back off (collision path).
    let mut m = machine(&rom(16, 8, true), true);
    m.frame(&[false; 16]).unwrap();
    let d = m.display();
    let lit = (0..32)
        .flat_map(|y| (0..64).map(move |x| d.get(x, y)))
        .filter(|v| *v)
        .count();
    assert_eq!(lit, 0, "second DXY0 did not XOR the sprite off");
}

#[test]
fn dxyn0_clip_mode_does_not_wrap() {
    // v0=56, row 15 (0xFF,0xFF): left byte lights x 56..63; with clip on,
    // the right byte's x 64..71 are dropped, not wrapped to x 0..7.
    let mut m = machine(&rom(56, 0, false), true);
    m.frame(&[false; 16]).unwrap();
    let d = m.display();
    assert!(d.get(63, 15), "clipped sprite lost its last visible column");
    assert!(!d.get(0, 15), "clipped sprite wrapped to col 0 (clip bug)");
    let lit = (0..64).filter(|x| d.get(*x, 15)).count();
    assert_eq!(lit, 8, "row 15 should light exactly the 8 visible cols");
}

#[test]
fn dxyn0_chip8_mode_still_draws_nothing() {
    // Regression guard for the m2 ruling: with sprite16 off (CHIP-8 ROMs),
    // N=0 stays the undefined 0-row draw.
    let mut m = machine(&rom(16, 8, false), false);
    m.frame(&[false; 16]).unwrap();
    let d = m.display();
    let lit = (0..32)
        .flat_map(|y| (0..64).map(move |x| d.get(x, y)))
        .filter(|v| *v)
        .count();
    assert_eq!(lit, 0, "CHIP-8 DXY0 drew pixels (m2 convention broken)");
}
