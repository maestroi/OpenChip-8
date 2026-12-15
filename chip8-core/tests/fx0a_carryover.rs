//! FX0A carry-over across an adjacent two-key wait (GOAL line 13: "after a hit
//! it waits for a key" — one key; GOAL line 44 keeps finish-on-RELEASE).
//!
//! danm8ku's `show_you_lose_screen` (danm8ku.8o, .git/openloop-ref) is
//! `clear; sprite OUCH; sprite OUCH; v0 := key; v0 := key; ret` — TWO adjacent
//! FX0A (binary 0x3A6 F00A, 0x3A8 F00A, 0x3AA 00EE). A terminal sends only key
//! presses (GOAL line 44), so one tap = one press + one synthesized release.
//! That release must finish BOTH waits, else the first press at OUCH is
//! swallowed and the player sees a dead game (QA 2026-12-13). A press with no
//! release must still NOT finish (m10_fx0a); this ROM has two FX0A so the
//! carry-over must not leak into a press-only stall either.
//!
//! ROM (loads at 0x200):
//!   0x200: F0 0A   FX0A  (V0 = key)
//!   0x202: F0 0A   FX0A  (adjacent second wait — the danm8ku OUCH pattern)
//!   0x204: A2 0E   I = 0x20E
//!   0x206: 71 08   V1 = 8
//!   0x208: D0 11   draw 1 row at (V0, V1)
//!   0x20A: 12 0A   self-loop (draw happens once, then spin)
//!   0x20E: D0 00   sprite row 0xD0 -> pixels (V0,8),(V0+1,8),(V0+3,8)

use chip8_core::{Machine, Settings};

const ROM: &[u8] = &[
    0xF0, 0x0A, // FX0A
    0xF0, 0x0A, // FX0A (adjacent)
    0xA2, 0x0E, // I = 0x20E
    0x71, 0x08, // V1 = 8
    0xD0, 0x11, // D011: draw 1 row at (V0, V1)
    0x12, 0x0A, // jump 0x20A (self)
    0x00, 0x00, // pad 0x20C
    0xD0, 0x00, // sprite row at 0x20E
];

fn lit_count(m: &Machine) -> usize {
    let d = m.display();
    (0..d.width())
        .flat_map(|x| (0..d.height()).map(move |y| (x, y)))
        .filter(|&(x, y)| d.get(x, y))
        .count()
}

/// One tap (press frames 10-19, release at 20) must finish BOTH adjacent FX0A
/// so the draw runs. Red on the old build: FX0A#1 finishes on the release,
/// FX0A#2 stalls, the draw never runs -> lit_count 0.
#[test]
fn one_tap_finishes_two_adjacent_fx0a() {
    let mut m = Machine::new(ROM, Settings::default()).expect("rom loads");
    let mut keys = [false; 16];
    for frame in 0..40 {
        keys[3] = (10..20).contains(&frame);
        m.frame(&keys).expect("no halt");
    }
    let d = m.display();
    assert!(
        d.get(3, 8),
        "one tap must finish both FX0A and draw at (3,8), got {} lit px",
        lit_count(&m)
    );
    assert_eq!(lit_count(&m), 3, "sprite 0xD0 = 3 px, drawn exactly once");
    assert_eq!(m.cpu.v[0], 3, "V0 = released key index");
}

/// Carry-over must not turn a held key with NO release into a finish: the
/// screen stays blank (same guarantee m10_fx0a gives for a single FX0A).
#[test]
fn press_without_release_still_stalls() {
    let mut m = Machine::new(ROM, Settings::default()).expect("rom loads");
    let mut keys = [false; 16];
    keys[3] = true; // pressed, never released
    for _ in 0..60 {
        m.frame(&keys).expect("no halt");
    }
    assert_eq!(lit_count(&m), 0, "press-only must not finish either FX0A");
    assert_eq!(m.cpu.v[0], 0, "V0 must stay unset while FX0A waits");
}
