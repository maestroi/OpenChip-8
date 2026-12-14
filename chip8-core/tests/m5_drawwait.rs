//! M5 prereq rung 2: the display-wait (vblank) stall. GOAL's quirk table:
//! CHIP-8 "drawing a sprite waits for the next 60 Hz frame (at most 60
//! sprites a second)" — silicon8's WaitForInt state machine enforces exactly
//! one draw per frame with the timer ticking once between draws. `draw_wait`
//! was declared (cpu.rs Settings) with no use behind it: DXYN sets
//! `draw_flag` and nothing ever consumed it, so Machine::frame must stop the
//! frame's instruction budget after a draw when the quirk is on.
//!
//! Probe ROM (loads at 0x200): a 3-instruction loop draws one pixel (sprite
//! 0x80, a single column) at (V0, 16) and advances V0 by 4, so no two draws
//! ever share a pixel and the lit set is the union of draw start positions:
//!   0x200: 61 10   V1 = 16 (y)
//!   0x202: 70 00   V0 = 0 (x)
//!   0x204: A2 0C   I = 0x20C (sprite row)
//!   0x206: D0 11   draw 1 row at (V0, V1)
//!   0x208: 70 04   V0 += 4
//!   0x20A: 12 06   jump 0x206
//!   0x20C: 80      sprite: 1 lit pixel
//!
//! Expected values come from the reference semantics, not from this program's
//! output:
//! - draw_wait ON -> one draw per frame (silicon8 WaitForInt; the real
//!   5-quirks.8o vblank test: its 30-draw inner loop spans 30 of 180
//!   interrupts, v2 = 6). After 10 frames the last draw is at x = 4*9 = 36:
//!   pixels 0,4,..,36 lit (10 px), x = 40 untouched.
//! - draw_wait OFF -> instruction rate: the GOAL default 15 instr/frame;
//!   frame 1 runs the 3 setup instrs then draws at 0,4,8,12 (its 15th
//!   instruction is the JP), then 5 draws/frame = 49 draws total (k = 0..48),
//!   V0 ends at 196. A pixel is lit iff XOR-toggled an odd number of times:
//!   start 4r (r = k mod 16) toggles 4x for r = 0 (k = 0,16,32,48: dark) and
//!   3x for r = 1..15 (lit) -> 15 px at x = 4..60.

use chip8_core::{Machine, Settings};

const ROM: &[u8] = &[
    0x61, 0x10, // V1 = 0x10
    0x70, 0x00, // V0 = 0
    0xA2, 0x0C, // I = 0x20C
    0xD0, 0x11, // draw 1 row at (V0, V1)
    0x70, 0x04, // V0 += 4
    0x12, 0x06, // jump 0x206
    0x80, // sprite row: 1 lit pixel
];

fn lit_count(m: &Machine) -> usize {
    let d = m.display();
    (0..d.width())
        .flat_map(|x| (0..d.height()).map(move |y| (x, y)))
        .filter(|&(x, y)| d.get(x, y))
        .count()
}

/// draw_wait ON: at most one sprite per frame — after 10 frames the sprite
/// has advanced exactly 10 draw steps (x = 0..36); x = 40 is frame 11's draw
/// and must still be dark. Red on the old code (no stall: 50 draws wrap the
/// screen and x = 0 ends up XOR-dark).
#[test]
fn draw_wait_stalls_to_one_sprite_per_frame() {
    let mut m = Machine::new(
        ROM,
        Settings {
            draw_wait: true,
            ..Settings::default()
        },
    )
    .expect("rom loads");
    let keys = [false; 16];
    for _ in 0..10 {
        m.frame(&keys).expect("no halt");
    }
    let d = m.display();
    assert!(d.get(0, 16), "frame 1 draws at x=0");
    assert!(d.get(36, 16), "frame 10 draws at x=36 (one draw per frame)");
    assert!(
        !d.get(40, 16),
        "x=40 is frame 11's draw: the stall must hold it back"
    );
    assert!(!d.get(60, 16), "no draw beyond x=36 within 10 frames");
    assert_eq!(
        lit_count(&m),
        10,
        "exactly 10 draws in 10 frames, one pixel each"
    );
}

/// draw_wait OFF (SUPER-CHIP modern): draws run at instruction rate — 49
/// draws in 10 frames, V0 wraps past the screen edge, XOR parity leaves 15
/// pixels (only x=0 toggles 4x). The stall must not leak into the no-wait
/// platform.
#[test]
fn draw_wait_off_runs_at_instruction_rate() {
    let mut m = Machine::new(
        ROM,
        Settings {
            draw_wait: false,
            ..Settings::default()
        },
    )
    .expect("rom loads");
    let keys = [false; 16];
    for _ in 0..10 {
        m.frame(&keys).expect("no halt");
    }
    let d = m.display();
    assert!(!d.get(0, 16), "x=0 toggled 4x (k=0,16,32,48): even, dark");
    assert!(d.get(4, 16), "x=4 toggled 3x (k=1,17,33): lit");
    assert!(d.get(60, 16), "x=60 toggled 3x (k=15,31,47): lit");
    assert_eq!(
        lit_count(&m),
        15,
        "49 draws at instruction rate; XOR parity leaves 15 px"
    );
}
