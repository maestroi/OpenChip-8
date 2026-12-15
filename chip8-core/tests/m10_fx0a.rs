//! M10: FX0A finishes on key RELEASE (GOAL.md line 44: "FX0A finishes on
//! that release. A game never sees a key stuck down"). A press with no
//! release must NOT finish FX0A; press+release finishes it once with the
//! key value.
//!
//! ROM (loads at 0x200):
//!   0x200: F0 0A   FX0A  (V0 = key index when it finishes)
//!   0x202: A0 0C   I = 0x20C
//!   0x204: 71 08   V1 = 8
//!   0x206: D0 11   draw 1 row at (V0, V1) from I
//!   0x208: 12 08   self-loop (screen stays put after the draw)
//!   0x20C: D0 00   sprite row 0 = 0xD0 -> pixels (V0,8),(V0+1,8),(V0+3,8)

use chip8_core::{Machine, Settings};

const ROM: &[u8] = &[
    0xF0, 0x0A, // FX0A
    0xA2, 0x0C, // I = 0x20C
    0x71, 0x08, // V1 = 8
    0xD0, 0x11, // D011: draw at (V0, V1)
    0x12, 0x08, // jump 0x208 (self)
    0x00, 0x00, 0xD0, 0x00, // sprite row 0
];

fn lit_count(m: &Machine) -> usize {
    let d = m.display();
    (0..d.width())
        .flat_map(|x| (0..d.height()).map(move |y| (x, y)))
        .filter(|&(x, y)| d.get(x, y))
        .count()
}

/// GOAL line 44: a key held with NO release must not finish FX0A — the
/// screen stays blank (red on the old press-finish code, which drew here).
#[test]
fn fx0a_press_without_release_stalls() {
    let mut m = Machine::new(ROM, Settings::default()).expect("rom loads");
    let mut keys = [false; 16];
    keys[3] = true; // pressed, never released
    for _ in 0..60 {
        m.frame(&keys).expect("no halt");
    }
    assert_eq!(
        lit_count(&m),
        0,
        "press-only FX0A must not finish: screen blank, got {} lit px",
        lit_count(&m)
    );
    assert_eq!(m.cpu.v[0], 0, "V0 must stay unset while FX0A waits");
}

/// Press at frame 10, release at frame 20: FX0A finishes on the release,
/// draws exactly once at (V0=3, 8), and V0 holds the key index.
#[test]
fn fx0a_finishes_on_release_and_draws_once() {
    let mut m = Machine::new(ROM, Settings::default()).expect("rom loads");
    let mut keys = [false; 16];
    for frame in 0..40 {
        if (10..20).contains(&frame) {
            keys[3] = true;
        } else if frame >= 20 {
            keys[3] = false; // release at frame 20
        }
        m.frame(&keys).expect("no halt");
    }
    let d = m.display();
    assert!(d.get(3, 8), "release must finish FX0A and draw at (3,8)");
    assert_eq!(
        lit_count(&m),
        3,
        "sprite 0xD0 = 3 px, drawn exactly once (XOR re-draw would clear)"
    );
    assert_eq!(m.cpu.v[0], 3, "V0 = released key index");
}

/// The key value flows through: key 5 pressed+released draws at (5,8).
#[test]
fn fx0a_key_value_follows_the_key() {
    let mut m = Machine::new(ROM, Settings::default()).expect("rom loads");
    let mut keys = [false; 16];
    for frame in 0..40 {
        keys[5] = (10..20).contains(&frame);
        m.frame(&keys).expect("no halt");
    }
    let d = m.display();
    assert!(d.get(5, 8), "key 5 must draw at x=5");
    assert!(!d.get(3, 8), "no draw at x=3 for key 5");
    assert_eq!(m.cpu.v[0], 5);
}
