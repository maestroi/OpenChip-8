//! M2 tests: DXYN draws exactly N rows (N = low nibble of the opcode).
//! Expected values from the IBM-logo reference (checks/expected/ibm-logo.png,
//! Timendus chip8-test-suite via REFERENCES.md): the block letters occupy
//! half-rows 8..=22 and half-row 23 is blank; the ROM's six `D01F` draws
//! (N=15) must not spill into row 23.

use chip8_core::machine::Machine;
use chip8_core::Settings;

/// V0=0, V1=2, I=0x208, D01F (draw 15 rows), then 16 x 0xFF sprite bytes.
/// The 16th byte is a sentinel: a 16-row draw lights it at row 17.
const SYNTH: [u8; 24] = [
    0x60, 0x00, 0x61, 0x02, 0xA2, 0x08, 0xD0, 0x1F, // code at 0x200..0x208
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, // sprite rows 0..7 at 0x208
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, // rows 8..15 + sentinel
];

/// The real M2 acceptance ROM (roms/2-ibm-logo.ch8, 132 bytes).
const IBM_ROM: &[u8] = include_bytes!("../../roms/2-ibm-logo.ch8");

fn machine(rom: &[u8]) -> Machine {
    Machine::new(rom, Settings::default()).expect("rom fits")
}

#[test]
fn dxyn_f_draws_exactly_fifteen_rows() {
    let mut m = machine(&SYNTH);
    m.frame(&[false; 16]).unwrap();
    let d = m.display();
    // Rows 2..=16 (15 rows) fully lit at x 0..7.
    for y in 2..=16 {
        for x in 0..8 {
            assert!(d.get(x, y), "pixel ({x},{y}) missing in 15-row sprite");
        }
    }
    // Row 17 (y = 2 + 15) must be untouched: the sentinel byte is not drawn.
    for x in 0..8 {
        assert!(
            !d.get(x, 17),
            "pixel ({x},17): 16th row drawn (N nibble bug)"
        );
    }
    // Nothing else on screen.
    assert!(!d.get(8, 2));
    assert!(!d.get(0, 18));
}

#[test]
fn ibm_logo_rom_letters_end_at_row_22() {
    // 60 frames = the ACCEPTANCE command's frame count; the logo is drawn
    // within the first frames (ROM: 20 instructions then a self-loop).
    let mut m = machine(IBM_ROM);
    for _ in 0..60 {
        m.frame(&[false; 16]).unwrap();
    }
    let d = m.display();
    // Reference ibm-logo.png (block-majority downscale to 64x32): row 8 starts
    // the letters at x=12 ("I" top bar x12..=19), row 22 still has the letter
    // bottoms, row 23 is blank — the old 16-row draw put a junk row there.
    assert!(
        d.get(12, 8) && d.get(19, 8) && !d.get(20, 8),
        "I top bar != reference row 8"
    );
    assert!(
        (0..64).any(|x| d.get(x, 22)),
        "row 22 empty, reference has letter bottoms"
    );
    for x in 0..64 {
        assert!(!d.get(x, 23), "pixel ({x},23): sprite spilled past 15 rows");
    }
    for x in 0..64 {
        assert!(
            !d.get(x, 7),
            "pixel ({x},7): screen above letters not blank"
        );
    }
}
