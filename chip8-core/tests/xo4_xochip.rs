//! M4 tests: the XO-CHIP instruction set Chicken Scratch needs — 64 KB
//! memory, 16-bit I (`F000`) with conditional skips that skip the whole
//! double-wide instruction, register-range save/load (`5XY2`/`5XY3`) and the
//! generalized flag registers (`FN75`/`FN85`).
//!
//! Expected values come from XO-ChipSpecification.md and Octo's reference
//! emulator (js/emulator.js) semantics, never from this program's output:
//! - "i := long NNNN (0xF000, 0xNNNN) load i with a 16-bit address" and
//!   "The conditional skip instructions 0xEN9E, 0xENA1, 0x3XNN, 0x4XNN,
//!   0x5XY0 and 0x9XY0 will skip over this double-wide instruction, rather
//!   than skipping halfway through it."
//! - "save vx - vy (0x5XY2) save an inclusive range of registers to memory
//!   starting at i" / "load vx - vy (0x5XY3)"; "Reads or writes proceed in
//!   the order the register arguments are provided" (the spec's in-place
//!   reversal: `load v0 - v3` then `save v3 - v0`); "they do not
//!   postincrement i".
//! - "saveflags vx (0xFN75) save v0-vn to flag registers" / "loadflags vx
//!   (0xFN85) restore v0-vn from flag registers" (16 bytes, generalized).
//! - Extended Memory: "the COSMAC-VIP had a 16-bit address space" — 64 KB,
//!   so a 17 KB ROM (chickenScratch.ch8 is 17024 bytes) loads at 0x200.
//!
//! On the pre-M4 build F000/5XY2/5XY3/FN75/FN85 decode to the unknown-opcode
//! no-op and Memory is 4 KB, so every test below fails at runtime.

use chip8_core::{Machine, Settings};

/// F000 loads I with the 16-bit address that follows it.
#[test]
fn f000_loads_i_with_a_16_bit_address() {
    // 0x200: F000 8000 -> I = 0x8000 (above the 12-bit window); 0x204:
    // V1 marker; self-loop. Old build: F000 is a 2-byte no-op, the operand
    // bytes run as 8XY0, I stays 0.
    let rom = [
        0xF0, 0x00, // F000: i := long
        0x80, 0x00, //   0x8000
        0x61, 0x2A, // V1 = 0x2A (marker, reached on both builds)
        0x12, 0x04, // JP 0x204 (self)
    ];
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(15);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(
        m.cpu.i, 0x8000,
        "F000 must load I with the 16-bit address that follows it"
    );
}

/// A taken conditional skip lands past the whole double-wide F000.
#[test]
fn conditional_skip_skips_the_whole_f000_instruction() {
    // 0x202: 3XNN (V0 == 5, taken) must skip over "F000 612B" at 0x204 and
    // land on 0x208 — V1 (the F000 operand executed as an opcode on a
    // 2-byte skip) stays 0 and V2 is set.
    let rom = [
        0x60, 0x05, // V0 = 5
        0x30, 0x05, // 3XNN: V0 == 5 -> skip
        0xF0, 0x00, // F000 (the double-wide instruction to skip over)
        0x61, 0x2B, //   operand bytes: V1 = 0x2B if skipped halfway
        0x12, 0x0A, // JP 0x20A (reached by both paths)
        0x62, 0x2C, // V2 = 0x2C
        0x12, 0x0C, // self-loop
    ];
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(15);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(
        m.cpu.v[1], 0,
        "the skip must land past F000's operand bytes, not on them"
    );
    assert_eq!(
        m.cpu.v[2], 0x2C,
        "execution continues after the double-wide instruction"
    );
}

/// 64 KB memory: a 17 KB ROM loads at 0x200 and high addresses work.
#[test]
fn memory_is_64kb_and_holds_a_17kb_rom() {
    // chickenScratch.ch8 is 17024 bytes; the old 4 KB machine rejects it
    // (RomTooLarge). Marker bytes prove the ROM landed at 0x200.
    let mut rom = vec![0u8; 17024];
    rom[0] = 0x60;
    rom[1] = 0x42; // 0x200: V0 = 0x42 (marker)
    let mut m = Machine::new(&rom, Settings::default())
        .expect("a 17 KB ROM must fit the 64 KB space (Extended Memory)");
    m.mem.write(0x8000, 0x42);
    assert_eq!(
        m.mem.read(0x8000),
        0x42,
        "64 KB memory: address 0x8000 must be readable and writable"
    );
    assert_eq!(
        m.mem.read16(0x200),
        0x6042,
        "the ROM must load at 0x200 in the 64 KB space"
    );
}

/// 5XY2/5XY3: register ranges transfer in argument order, I unchanged.
#[test]
fn save_load_range_follows_argument_order_and_keeps_i() {
    // V0..V3 = 11 22 33 44; I = 0x220; 5302 (save v3 - v0) writes
    // 44 33 22 11 at 0x220.. (the spec's in-place reversal); clear V0..V3;
    // 5033 (load v0 - v3) restores 44 33 22 11. I never postincrements.
    let rom = [
        0x60, 0x11, // V0 = 0x11
        0x61, 0x22, // V1 = 0x22
        0x62, 0x33, // V2 = 0x33
        0x63, 0x44, // V3 = 0x44
        0xA2, 0x20, // I = 0x220 (zero RAM data area)
        0x53, 0x02, // save v3 - v0 (X=3, Y=0, N=2)
        0x60, 0x00, // clear V0..V3
        0x61, 0x00, 0x62, 0x00, 0x63, 0x00, 0x50, 0x33, // load v0 - v3 (X=0, Y=3, N=3)
        0x12, 0x16, // JP 0x216 (self, past the load)
    ];
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(15);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(
        (m.cpu.v[0], m.cpu.v[1], m.cpu.v[2], m.cpu.v[3]),
        (0x44, 0x33, 0x22, 0x11),
        "save v3 - v0 then load v0 - v3 must reverse in place"
    );
    assert_eq!(m.cpu.i, 0x220, "5XY2/5XY3 do not postincrement I");
}

/// FN75/FN85: saveflags/loadflags generalize SCHIP's flag registers to V0..VN.
#[test]
fn fn75_fn85_save_and_restore_the_flag_registers() {
    // V0..V2 = 11 22 33; F275 (saveflags v2); clear; F285 (loadflags v2)
    // restores them.
    let rom = [
        0x60, 0x11, // V0 = 0x11
        0x61, 0x22, // V1 = 0x22
        0x62, 0x33, // V2 = 0x33
        0xF2, 0x75, // saveflags v2
        0x60, 0x00, // clear V0..V2
        0x61, 0x00, 0x62, 0x00, 0xF2, 0x85, // loadflags v2
        0x12, 0x10, // JP 0x210 (self)
    ];
    let mut m = Machine::new(&rom, Settings::default()).expect("rom fits");
    m.set_tickrate(15);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(
        (m.cpu.v[0], m.cpu.v[1], m.cpu.v[2]),
        (0x11, 0x22, 0x33),
        "FN75/FN85 must save and restore V0..VN"
    );
}
