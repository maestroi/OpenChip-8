//! M5 prereq rung 3: the 8XY3 (XOR) VF gate. GOAL's settings table:
//! `8XY1`/`8XY2`/`8XY3` (OR/AND/XOR) — CHIP-8 (menu 1) "set VF to 0",
//! SUPER-CHIP modern (menu 2) "leave VF alone". The real 5-quirks.8o
//! vfQuirk test (`.git/openloop-ref/5-quirks.8o` ~line 355): `v0 ^= v0;
//! if vF == 0 then v7 := 1` for CHIP8 (v7 must light -> VF reset to 0),
//! and for SCHIP/XO-CHIP `if v7 == 0 then i := flag-ok` (v7 must stay 0
//! -> VF untouched). cpu.rs's OR (8XY1) and AND (8XY2) arms already
//! carry the `or_mask_vf` gate; the XOR arm was bare `v[x] ^= v[y]`,
//! so the CHIP-8 leg read VF RESET ERR2 (CHECKS.md quirks-chip8-leg).
//!
//! Probe ROM (loads at 0x200):
//!   0x200: 60 0A   V0 = 0x0A
//!   0x202: 6F 0F   VF = 0x0F   (a known non-zero flag to preserve/reset)
//!   0x204: 80 03   V0 ^= V0    (8XY3 with X = Y = 0: result 0 either way)
//!   0x206: 12 06   jump 0x206  (harmless sled)
//!
//! Expected values from GOAL's table + the 5-quirks source, not from our
//! output: after one frame V0 == 0 in both modes; VF == 0 with the quirk
//! on (CHIP-8), VF == 0x0F untouched with it off (SCHIP modern).

use chip8_core::{Machine, Settings};

const ROM: &[u8] = &[
    0x60, 0x0A, // V0 = 0x0A
    0x6F, 0x0F, // VF = 0x0F
    0x80, 0x03, // V0 ^= V0 (8XY3: x=0, y=0, n=3)
    0x12, 0x06, // jump 0x206 (sled)
];

fn run(or_mask_vf: bool) -> (u8, u8) {
    let mut m = Machine::new(
        ROM,
        Settings {
            or_mask_vf,
            ..Settings::default()
        },
    )
    .expect("rom loads");
    let keys = [false; 16];
    m.frame(&keys).expect("no halt");
    (m.cpu.v[0], m.cpu.v[0xF])
}

/// CHIP-8 (menu 1): GOAL table "set VF to 0" for 8XY3; 5-quirks' vfQuirk
/// lights v7 only `if vF == 0` after `v0 ^= v0`. Red on the old code:
/// the bare XOR arm left VF = 0x0F.
#[test]
fn xor_resets_vf_when_quirk_on() {
    let (v0, vf) = run(true);
    assert_eq!(v0, 0, "8XY3 result: V0 ^= V0 = 0");
    assert_eq!(
        vf, 0,
        "CHIP-8 8XY3 must reset VF to 0 (GOAL table; 5-quirks vfQuirk)"
    );
}

/// SUPER-CHIP modern (menu 2): GOAL table "leave VF alone"; 5-quirks'
/// vfQuirk keeps v7 = 0 (`if v7 == 0 then flag-ok`) for SCHIP/XO-CHIP,
/// i.e. VF must still hold 0x0F after the XOR.
#[test]
fn xor_leaves_vf_alone_when_quirk_off() {
    let (v0, vf) = run(false);
    assert_eq!(v0, 0, "8XY3 result: V0 ^= V0 = 0");
    assert_eq!(
        vf, 0x0F,
        "SCHIP modern 8XY3 must leave VF alone (GOAL table; 5-quirks vfQuirk)"
    );
}
