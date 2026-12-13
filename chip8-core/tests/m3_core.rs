//! M3 tests: the two parked core bugs the M3 references (3-corax+, 4-flags)
//! exercise — 8XY5/8XY7 operand order and DXYN collision flag polarity.
//! Expected values from .git/openloop-ref/chip8-doc.md (Timendus doc):
//! 8XY5: VX = VX - VY, VF = 0 on underflow else 1; 8XY7: VX = VY - VX,
//! VF = 1 if no underflow; DXYN: pixels XORed, VF = 1 if a collision occurs.

use chip8_core::machine::Machine;
use chip8_core::Settings;

fn machine(rom: &[u8]) -> Machine {
    Machine::new(rom, Settings::default()).expect("rom fits")
}

#[test]
fn xy5_subtracts_vy_from_vx_with_borrow_flag() {
    // V0=7, V1=3, 8XY5 -> V0=4, VF=1 (no underflow).
    let rom = [0x60u8, 0x07, 0x61, 0x03, 0x80, 0x15];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0], 4, "8XY5: VX must be VX - VY (7-3=4)");
    assert_eq!(m.cpu.v[0xF], 1, "8XY5: no underflow -> VF=1");

    // V0=3, V1=7, 8XY5 -> V0=0xFC, VF=0 (underflow).
    let rom2 = [0x60u8, 0x03, 0x61, 0x07, 0x80, 0x15];
    let mut m = machine(&rom2);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0], 0xFC, "8XY5: underflow wraps (3-7=0xFC)");
    assert_eq!(m.cpu.v[0xF], 0, "8XY5: underflow -> VF=0");
}

#[test]
fn xy7_subtracts_vx_from_vy_with_flag() {
    // V0=3, V1=7, 8XY7 -> V0=4, VF=1 (no underflow).
    let rom = [0x60u8, 0x03, 0x61, 0x07, 0x80, 0x17];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0], 4, "8XY7: VX must be VY - VX (7-3=4)");
    assert_eq!(m.cpu.v[0xF], 1, "8XY7: no underflow -> VF=1");

    // V0=7, V1=3, 8XY7 -> V0=0xFC, VF=0 (underflow).
    let rom2 = [0x60u8, 0x07, 0x61, 0x03, 0x80, 0x17];
    let mut m = machine(&rom2);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0], 0xFC, "8XY7: underflow wraps (3-7=0xFC)");
    assert_eq!(m.cpu.v[0xF], 0, "8XY7: underflow -> VF=0");
}

#[test]
fn dxyn_collision_flag_and_xor() {
    // One draw over blank space: VF=0, pixels lit (XOR == OR here).
    //   V0=0 V1=0 I=0x208 D012 (2 rows of 0xFF)
    let one = [0x60u8, 0x00, 0x61, 0x00, 0xA2, 0x08, 0xD0, 0x12, 0xFF, 0xFF];
    let mut m = machine(&one);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0xF], 0, "first draw over blank: no collision");
    for y in 0..2 {
        for x in 0..8 {
            assert!(m.display().get(x, y), "pixel ({x},{y}) lit by first draw");
        }
    }

    // Second draw at the same spot: XOR clears, VF=1 (collision).
    let two = [
        0x60u8, 0x00, 0x61, 0x00, 0xA2, 0x08, 0xD0, 0x12, 0xD0, 0x12, 0xFF, 0xFF,
    ];
    let mut m = machine(&two);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0xF], 1, "overlapping draw must set VF (collision)");
    for y in 0..2 {
        for x in 0..8 {
            assert!(!m.display().get(x, y), "pixel ({x},{y}) must be XORed off");
        }
    }
}

#[test]
fn xy0_skips_check_the_y_nibble_not_the_low_byte() {
    // 5XY0 (chip8-doc.md): skip if VX == VY. The low byte is 0xY0, so a
    // Y != 0 opcode like 5010 must still skip — the old `n == 0` byte check
    // only skipped when Y == 0 (corax+ 5xy0/9xy0/Fx29 showed image-no).
    // v0=5, v1=5, 5010 skip, 6201 sentinel: skipped -> v2 stays 0.
    let rom = [0x60u8, 0x05, 0x61, 0x05, 0x50, 0x10, 0x62, 0x01];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[2], 0, "5XY0 with Y=1 must skip when VX == VY");

    // Unequal: no skip -> sentinel runs.
    let rom = [0x60u8, 0x05, 0x61, 0x06, 0x50, 0x10, 0x62, 0x01];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[2], 1, "5XY0 must not skip when VX != VY");

    // 9XY0: skip if VX != VY (Y=6 -> low byte 0x60).
    let rom = [0x60u8, 0x05, 0x66, 0x06, 0x90, 0x60, 0x62, 0x01];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[2], 0, "9XY0 with Y=6 must skip when VX != VY");

    let rom = [0x60u8, 0x05, 0x66, 0x05, 0x90, 0x60, 0x62, 0x01];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[2], 1, "9XY0 must not skip when VX == VY");
}

#[test]
fn cxnn_draws_cover_every_mask_bit_like_the_corax_cx_test() {
    // corax+ CX test (roms/3-corax+.ch8): 64 draws of (CXNN & 0xA5) must OR
    // to 0xA5 with AND 0, and the same for 0x5A — the pass condition of the
    // reference screen. The skeleton (I ^ PC ^ DT) random failed it.
    let mut rom = vec![0x61u8, 0x00, 0x62, 0xFF, 0x63, 0x00, 0x64, 0xFF];
    for _ in 0..64 {
        rom.extend_from_slice(&[0xC6, 0xA5, 0x81, 0x61, 0x82, 0x62]);
    }
    for _ in 0..64 {
        rom.extend_from_slice(&[0xC6, 0x5A, 0x83, 0x61, 0x84, 0x62]);
    }
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap(); // 15 instrs
    for _ in 1..30 {
        m.frame(&[false; 16]).unwrap();
    }
    assert_eq!(m.cpu.v[1], 0xA5, "OR of 64 CXNN&0xA5 draws must cover 0xA5");
    assert_eq!(m.cpu.v[2], 0, "AND of 64 CXNN&0xA5 draws must be 0");
    assert_eq!(m.cpu.v[3], 0x5A, "OR of 64 CXNN&0x5A draws must cover 0x5A");
    assert_eq!(m.cpu.v[4], 0, "AND of 64 CXNN&0x5A draws must be 0");
}

#[test]
fn cxnn_alternating_masks_pass_the_corax_cx_coverage() {
    // corax+ CX samples every OTHER draw per mask (A5, 5A, A5, ...): the 0xA5
    // draws are states 1,3,5,... An LCG (5s+17) alternates state parity, so
    // every 0xA5 draw shares bit 0 and the AND never reaches 0 — the reference
    // screen stayed image-no. A maximal LFSR passes for every seed.
    let mut rom = vec![0x61u8, 0x00, 0x62, 0xFF, 0x63, 0x00, 0x64, 0xFF];
    for _ in 0..10 {
        rom.extend_from_slice(&[0xC6, 0xA5, 0x81, 0x61, 0x82, 0x62]);
        rom.extend_from_slice(&[0xC6, 0x5A, 0x83, 0x61, 0x84, 0x62]);
    }
    let mut m = machine(&rom);
    for _ in 0..12 {
        m.frame(&[false; 16]).unwrap();
    }
    assert_eq!(
        m.cpu.v[1], 0xA5,
        "OR of interleaved CXNN&0xA5 draws must cover 0xA5"
    );
    assert_eq!(
        m.cpu.v[2], 0,
        "AND of interleaved CXNN&0xA5 draws must be 0 (LCG parity bug)"
    );
    assert_eq!(
        m.cpu.v[3], 0x5A,
        "OR of interleaved CXNN&0x5A draws must cover 0x5A"
    );
    assert_eq!(
        m.cpu.v[4], 0,
        "AND of interleaved CXNN&0x5A draws must be 0"
    );
}

#[test]
fn arithmetic_flags_win_over_the_destination_when_f_is_an_operand() {
    // corax+ flags test: `vF += v1` (VF=20, v1=15) must leave VF=0 — the
    // carry flag overwrites the arithmetic result when X is F. The old code
    // wrote VF first, then v[x], so VF ended as the SUM (35), and with Y=F
    // the flag write clobbered the operand itself (8F15 -> VF = 1-15 = 0xF2).
    // 8XY4: x==F, no carry.
    let rom = vec![0x6Fu8, 0x14, 0x61, 0x0F, 0x8F, 0x14];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(
        m.cpu.v[0xF], 0,
        "8XY4 with X=F: VF must be the carry flag (0)"
    );

    // 8XY4: x!=F, y==F — operand must not be clobbered by the flag write.
    let rom = vec![0x62u8, 0xC8, 0x6Fu8, 0x64, 0x82, 0xF4];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[2], 0x2C, "8XY4 with Y=F: VX = VX + VF");
    assert_eq!(m.cpu.v[0xF], 1, "8XY4 carry sets VF");

    // 8XY5: y==F (v3=20, vF=15 -> v3=5, VF=1); old code gave 20-1=19.
    let rom = vec![0x63u8, 0x14, 0x6Fu8, 0x0F, 0x83, 0xF5];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[3], 5, "8XY5 with Y=F: VX = VX - VF");
    assert_eq!(m.cpu.v[0xF], 1, "8XY5 no borrow sets VF=1");

    // 8XY5: x==F (VF=20, v1=15 -> VF=1); old code gave 1-15=0xF2.
    let rom = vec![0x6Fu8, 0x14, 0x61, 0x0F, 0x8F, 0x15];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0xF], 1, "8XY5 with X=F: VF must be the borrow flag");

    // 8XY7: y==F (v3=15, vF=20 -> v3=5, VF=1); old code gave 1-15=0xF2.
    let rom = vec![0x63u8, 0x0F, 0x6Fu8, 0x14, 0x83, 0xF7];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[3], 5, "8XY7 with Y=F: VX = VF - VX");

    // 8XY7: x==F (VF=10, v1=15 -> VF=1); old code gave 15-1=14.
    let rom = vec![0x6Fu8, 0x0A, 0x61, 0x0F, 0x8F, 0x17];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0xF], 1, "8XY7 with X=F: VF must be the borrow flag");

    // 8XY6: x==F with LSB set (VF=61 -> VF=1, vF=30); old code shifted the
    // just-written flag (1>>1=0).
    let rom = vec![0x6Fu8, 0x3D, 0x8F, 0xF6];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0xF], 1, "8XY6 with X=F: VF must be the old LSB");
    // flags test: `v3 := vF` after the shift picks up the flag-overwritten VF.
    let rom = vec![0x6Fu8, 0x3D, 0x8F, 0xF6, 0x83, 0xF0];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[3], 1, "v3 := vF must see VF=1 (flag overwrote 30)");

    // 8XYE: x==F with MSB set (VF=188 -> VF=1); old code gave 1<<1=2.
    let rom = vec![0x6Fu8, 0xBC, 0x8F, 0xFE, 0x83, 0xF0];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[3], 1, "v3 := vF must see VF=1 (flag overwrote 120)");
    let rom = vec![0x6Fu8, 0xBC, 0x8F, 0xFE];
    let mut m = machine(&rom);
    m.frame(&[false; 16]).unwrap();
    assert_eq!(m.cpu.v[0xF], 1, "8XYE with X=F: VF must be the old MSB");
}
