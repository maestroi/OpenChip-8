//! M10: binding runs with the settings chip8Archive ships it (programs.json
//! "binding" options + GOAL.md line 37): platform schip, tickrate 1000
//! instr/frame, shiftQuirks false = shift VY into VX, loadStoreQuirks false =
//! I advances, clipQuirks TRUE = sprites clip at the edges, jumpQuirks false =
//! BNNN jumps to NNN + V0.
use chip8_cli::profile::{for_rom, Platform};

#[test]
fn binding_profile_matches_programs_json() {
    let p = for_rom("binding.ch8");
    // programs.json "binding": "platform": "schip" (GOAL.md: SUPER-CHIP, hires)
    assert_eq!(p.platform, Platform::Schip);
    // programs.json "binding": "tickrate": 1000 (GOAL.md line 37)
    assert_eq!(p.instrs_per_frame, 1000);
    // shiftQuirks false => shift VY into VX (GOAL quirk table, 8XY6/8XYE)
    assert!(p.settings.shift_vy);
    // loadStoreQuirks false => FX55/FX65 end with I at I+X+1
    assert!(!p.settings.load_store_i);
    // clipQuirks TRUE => sprites clip at the edges (GOAL line 37: "clipped
    // at the edges") — unlike danm8ku/br8kout, which wrap.
    assert!(p.settings.clip);
    // jumpQuirks false => BNNN jumps to NNN + V0
    assert!(!p.settings.jump_base);
    // plain opcodes otherwise: sprites never wait, OR/AND/XOR leave VF alone
    assert!(!p.settings.draw_wait);
    assert!(!p.settings.or_mask_vf);
}
