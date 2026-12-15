//! M8 tests: BNNN jump-base semantics. Expected value from the references:
//! chip8-doc.md (Timendus) "BNNN | JMP V0, NNN | CHIP-8 | Set the PC to NNN
//! plus the value in V0" and GOAL.md's quirk table ("BNNN | jump to NNN + V0").
//! danm8ku.8o's enemy dispatch (`JP V0,715` at 0x572, a jump table based at
//! 0x715) depends on it: dropping NNN jumps into zero memory and the game
//! stack-overflows instead of playing (seen live: "halted: StackOverflow").

use chip8_core::machine::Machine;
use chip8_core::Settings;

#[test]
fn bnnn_jumps_to_nnn_plus_v0() {
    // 0x200: V0 = 0x10; 0x202: B210 -> PC = 0x210 + 0x10 = 0x220;
    // 0x220: V1 = 0x21 (marker); 0x222: JP 0x202 (loop back, stable).
    // Buggy (NNN dropped): PC = V0 = 0x10 -> zero memory walk, V1 stays 0.
    let mut rom = vec![0u8; 0x24];
    rom[0x00] = 0x60;
    rom[0x01] = 0x10; // LD V0, 0x10
    rom[0x02] = 0xB2;
    rom[0x03] = 0x10; // B210: PC = 0x210 + V0
    rom[0x20] = 0x61;
    rom[0x21] = 0x21; // LD V1, 0x21 (0x220)
    rom[0x22] = 0x12;
    rom[0x23] = 0x02; // JP 0x202
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(15);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(
        m.cpu.v[1], 0x21,
        "BNNN must jump to NNN + V0 (0x210 + 0x10 = 0x220), not V0 alone"
    );
}
