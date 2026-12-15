//! M9: the return stack must not hard-error past 16 levels. supersquare's
//! crash -> restart cycle grows sp (measured: game 1 draw peak sp=9, game 2
//! peak sp=15, then "halted: StackOverflow" at frame 3158 on the second
//! crash), so a strict 16-level stack halts the shipped game mid-check.
//! chip8-doc.md says calls are "generally" limited to 16 (a guideline; the
//! docs do not mandate a halt), and SuperChip.md's "no known program uses
//! more than 12" is falsified by this ROM; ./checks/m9.sh requires the game
//! to survive restarts. So the stack grows on demand; 20 nested calls must
//! not halt. NOTE: opcodes here are 16-bit (chip8-doc.md), so a CALL is one
//! 2-byte word `2NNN`.

use chip8_core::{Machine, Settings};

#[test]
fn nested_calls_beyond_16_do_not_halt() {
    // Level i at address 0x200+4i: `CALL 0x204+4i` (the next level; level 19
    // calls the RET at 0x250), 0x0000 filler between. Descent pushes 20
    // frames — the 17th call overflows a fixed [u16; 16] stack.
    let mut rom = vec![0u8; 0x252];
    for i in 0..20usize {
        let word = 0x2000u16 | (0x204 + 4 * i) as u16;
        rom[4 * i] = (word >> 8) as u8;
        rom[4 * i + 1] = word as u8;
    }
    rom[0x50] = 0x00; // RET at address 0x250
    rom[0x51] = 0xEE;
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(25);
    m.frame(&[false; 16])
        .expect("20 nested calls must not halt — the stack grows past 16");
}
