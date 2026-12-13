//! M9: SUPER-CHIP 00FF/00FE resolution switch (SuperChip.md: 00FF hires
//! 128x64, 00FE lores 64x32). supersquare.ch8 begins by switching to hires,
//! so the headless screenshot must come out 128x64.

use chip8_core::{Machine, Resolution, Settings};

fn run(rom: &[u8]) -> Machine {
    let mut m = Machine::new(rom, Settings::default()).expect("rom loads");
    m.frame(&[false; 16]).expect("no halt");
    m
}

#[test]
fn hires_switch_00ff() {
    let m = run(&[0x00, 0xFF]);
    let d = m.display();
    assert_eq!(
        d.resolution(),
        Resolution::Hires,
        "00FF must switch to hires"
    );
    assert_eq!((d.width(), d.height()), (128, 64), "hires dims");
}

#[test]
fn lores_switch_00fe_returns() {
    let m = run(&[0x00, 0xFF, 0x00, 0xFE]);
    let d = m.display();
    assert_eq!(
        d.resolution(),
        Resolution::Lores,
        "00FE must return to lores"
    );
    assert_eq!((d.width(), d.height()), (64, 32), "lores dims");
}

#[test]
fn draw_after_hires_switch_uses_128_width() {
    // 00FF; V0=100; V1=0; I=0x20A (sprite); DXYN 8 rows; sprite row0 = 0x80
    let rom: &[u8] = &[
        0x00, 0xFF, 0x60, 0x64, 0x61, 0x00, 0xA2, 0x0A, 0xD0, 0x18, 0x80, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00,
    ];
    let m = run(rom);
    let d = m.display();
    assert_eq!(d.resolution(), Resolution::Hires);
    assert!(
        d.get(100, 0),
        "sprite at x=100 must land (needs 128-wide buffer)"
    );
    assert!(!d.get(99, 0), "only the sprite's one pixel is on");
    assert!(!d.get(101, 0));
}
