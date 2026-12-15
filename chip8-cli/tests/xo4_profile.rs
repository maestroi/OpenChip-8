//! M4: chickenScratch.ch8 carries its programs.json settings (GOAL line 25:
//! "500 instructions per frame; every quirk 0; colours background #D5A08C,
//! fill #7C4300, fill 2 #FD8100, blend #FD8100"), read the same way as the
//! SUPER-CHIP games' options.
//!
//! This file needs the new Profile::colors API, so on the pre-M4 build it
//! fails to compile — the runtime red-first proofs are xo4_xochip.rs and
//! xo4_colour.rs.

use chip8_cli::profile;

#[test]
fn chicken_scratch_profile_is_the_programs_json_settings() {
    let p = profile::for_rom("chickenScratch.ch8");
    assert_eq!(
        p.platform,
        profile::Platform::Xochip,
        "programs.json platform: xochip"
    );
    assert_eq!(
        p.instrs_per_frame, 500,
        "programs.json options.tickrate: 500 instructions per frame"
    );
    let s = p.settings();
    assert!(
        s.shift_vy && !s.load_store_i && !s.draw_wait && !s.clip && !s.or_mask_vf && !s.jump_base,
        "every quirk 0 = the XO-CHIP behaviour set (GOAL line 23): shift VY \
         into VX, VF left alone, I advances, no draw wait, edge sprites wrap, \
         BNNN = NNN + V0; got {s:?}"
    );
    let c = p
        .colors
        .expect("programs.json colours: background/fill/fill2/blend");
    assert_eq!(c.bg, [0xD5, 0xA0, 0x8C], "backgroundColor #D5A08C");
    assert_eq!(c.fill, [0x7C, 0x43, 0x00], "fillColor #7C4300");
    assert_eq!(c.fill2, [0xFD, 0x81, 0x00], "fillColor2 #FD8100");
    assert_eq!(c.blend, [0xFD, 0x81, 0x00], "blendColor #FD8100");
}
