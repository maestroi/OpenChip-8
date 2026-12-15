//! M8: danm8ku runs with the settings chip8Archive ships it (programs.json
//! options + GOAL.md "Facts about the target"): tickrate 1000 instr/frame,
//! shiftQuirks false = shift VY into VX, loadStoreQuirks false = I advances,
//! clipQuirks false = sprites wrap, jumpQuirks false = BNNN jumps NNN + V0.
use chip8_cli::profile::{for_rom, Platform};

#[test]
fn danm8ku_profile_matches_programs_json() {
    let p = for_rom("danm8ku.ch8");
    assert_eq!(p.platform, Platform::Chip8);
    // programs.json "danm8ku": "tickrate": 1000 (GOAL.md: 1000 instructions per frame)
    assert_eq!(p.instrs_per_frame, 1000);
    // shiftQuirks false => shift VY into VX (GOAL quirk table, 8XY6/8XYE)
    assert!(p.settings.shift_vy);
    // loadStoreQuirks false => FX55/FX65 end with I at I+X+1
    assert!(!p.settings.load_store_i);
    // clipQuirks false => sprites wrap around the edges
    assert!(!p.settings.clip);
    // jumpQuirks false => BNNN jumps to NNN + V0
    assert!(!p.settings.jump_base);
    // plain CHIP-8: sprites never wait, OR/AND/XOR leave VF alone
    assert!(!p.settings.draw_wait);
    assert!(!p.settings.or_mask_vf);
}
