//! M5: the BNNN jump quirk. GOAL's settings table: `BNNN` — CHIP-8
//! (menu 1) "jump to NNN + V0", SUPER-CHIP modern (menu 2) "jump to
//! XNN + VX" where X is the top nibble of NNN. The real 5-quirks.8o
//! jump test (`v0 := 0x98; vE := 0x9C; jump0 0xE00`) lands on one of
//! two routines: disassembly of roms/5-quirks.ch8 shows 0xE98 =
//! `6500` (V5 := 0, the NNN+V0 landing) and 0xE9C = `6501` (V5 := 1,
//! the NNN+VX landing); quirks-resume requires v5 == 0 for CHIP8 and
//! v5 != 0 for SCHIP_MODERN, so the SUPER-CHIP leg read a cross (✗)
//! while cpu.rs's BNNN arm added V0 in both branches.
//!
//! Probe ROM (loads at 0x200), mirroring the ROM's own test:
//!   0x200: 60 98   V0 = 0x98
//!   0x202: 6E 9C   VE = 0x9C
//!   0x204: BE 00   B 0xE00
//!   0xE98: 65 00   V5 = 0  (chip8 landing)   0xE9A: 1E 9A (loop)
//!   0xE9C: 65 01   V5 = 1  (vx landing)      0xE9E: 1E 9E (loop)
//!
//! Expected values from the 5-quirks disassembly + GOAL's table, not
//! from our output: quirk on -> V5 == 1 (PC = 0xE00 + V[E] = 0xE9C);
//! quirk off -> V5 == 0 (PC = 0xE00 + V0 = 0xE98).

use chip8_core::{Machine, Settings};

const SIZE: usize = 0xCA0; // covers addresses 0x200..0xE9F

fn probe_rom() -> Vec<u8> {
    let mut rom = vec![0u8; SIZE];
    rom[0x00] = 0x60;
    rom[0x01] = 0x98; // V0 = 0x98
    rom[0x02] = 0x6E;
    rom[0x03] = 0x9C; // VE = 0x9C
    rom[0x04] = 0xBE;
    rom[0x05] = 0x00; // B 0xE00
    rom[0x06] = 0x12;
    rom[0x07] = 0x06; // sled: jump 0x206 (a miss loops here, V5 stays 0)
                      // 0xE98 (file offset 0xC98): V5 = 0, then loop here
    rom[0xC98] = 0x65;
    rom[0xC99] = 0x00;
    rom[0xC9A] = 0x1E;
    rom[0xC9B] = 0x9A;
    // 0xE9C (file offset 0xC9C): V5 = 1, then loop here
    rom[0xC9C] = 0x65;
    rom[0xC9D] = 0x01;
    rom[0xC9E] = 0x1E;
    rom[0xC9F] = 0x9E;
    rom
}

fn run(jump_base: bool) -> u8 {
    let mut m = Machine::new(
        &probe_rom(),
        Settings {
            jump_base,
            ..Settings::default()
        },
    )
    .expect("rom loads");
    m.set_tickrate(15);
    m.frame(&[false; 16]).expect("no halt");
    m.cpu.v[5]
}

/// SUPER-CHIP modern (menu 2): GOAL table "jump to XNN + VX" — B 0xE00
/// with V0 = 0x98 and VE = 0x9C must land at 0xE9C (V5 := 1), the
/// 5-quirks routine that requires v5 != 0 for SCHIP_MODERN. Red on the
/// old build: the BNNN arm added V0 in both branches -> landed 0xE98,
/// V5 = 0, the schip leg's JUMPING row read a cross.
#[test]
fn bnnn_uses_vx_when_jump_quirk_on() {
    assert_eq!(
        run(true),
        1,
        "SUPER-CHIP modern BNNN must jump to NNN + V[X] (X = top nibble: \
         0xE00 + V[E] = 0xE9C), not NNN + V0"
    );
}

/// CHIP-8 (menu 1): GOAL table "jump to NNN + V0" — the same B 0xE00
/// must land at 0xE98 (V5 := 0), the 5-quirks routine that requires
/// v5 == 0 for CHIP8. Guard: green on both sides.
#[test]
fn bnnn_uses_v0_when_quirk_off() {
    assert_eq!(
        run(false),
        0,
        "CHIP-8 BNNN must jump to NNN + V0 (0xE00 + 0x98 = 0xE98)"
    );
}
