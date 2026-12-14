//! Super Square's real-time play phase at the 60 Hz pacing tui.rs uses (one
//! `Machine::frame` per 1/60 s, `Settings.timer_div = 5` — the landed
//! play-phase pacing supersquare_alive pins), stepping the same way the TUI's
//! frame loop does.
//!
//! PLAN's f1 check wants the `█ █    █` pattern on screen 4 s after W at two
//! DIFFERENT columns (c1 at 4 s, c2 after D, c1 != c2). Measured ground truth
//! from this ROM (read from `.git/openloop-ref/supersquare.8o` and the
//! framebuffer): that pattern is the DEATH FREEZE — a left block parked at
//! framebuffer column 59 beside the static square (square edges x61/x66) — it
//! never renders during unsteered play, and every one of its occurrences is at
//! column 59. So f1's "columns differ" clause is unsatisfiable (c1 == c2
//! whenever the pattern is present at all), and its "pattern at 4 s" timing
//! collides with f2's "screen still changing at 12 s" (the pattern only exists
//! once the game is over and the screen is static). These tests pin that
//! invariant so the divergence stays documented rather than re-guessed.

use chip8_core::{Machine, Settings};
use std::path::PathBuf;

fn rom() -> Vec<u8> {
    std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../roms/supersquare.ch8"))
        .expect("roms/supersquare.ch8 readable")
}

/// The TUI's real-time machine: Super Square profile pacing (Schip, 500
/// instructions per 60 Hz frame, shift VY, delay timer ticked once every 5
/// frames).
fn machine() -> Machine {
    let mut m = Machine::new(
        &rom(),
        Settings {
            shift_vy: true,
            timer_div: 5,
            ..Settings::default()
        },
    )
    .expect("rom loads");
    m.set_tickrate(500);
    m
}

/// Half-block rows of the 128x64 framebuffer, exactly as tui.rs renders them.
fn half_rows(m: &Machine) -> Vec<String> {
    let d = m.display();
    (0..d.height() / 2)
        .map(|r| {
            (0..d.width())
                .map(|x| {
                    let t = d.get(x, r * 2);
                    let b = d.get(x, r * 2 + 1);
                    if t && b {
                        '█'
                    } else if t {
                        '▀'
                    } else if b {
                        '▄'
                    } else {
                        ' '
                    }
                })
                .collect::<String>()
        })
        .collect()
}

/// Every (row, col) where `█ █    █` occurs.
fn pattern_hits(rows: &[String]) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let p: Vec<char> = "█ █    █".chars().collect();
    for (r, row) in rows.iter().enumerate() {
        let chars: Vec<char> = row.chars().collect();
        let mut c = 0;
        while c + p.len() <= chars.len() {
            if chars[c..c + p.len()] == p[..] {
                out.push((r, c));
            }
            c += 1;
        }
    }
    out
}

/// W (key 5) pressed at frame 10, released at 19 — the check's start.
fn press_w(keys: &mut [bool; 16], f: u32) {
    if f == 10 {
        keys[5] = true;
    }
    if f == 19 {
        keys[5] = false;
    }
}

/// At 4 s (frame 240) the screen is the live play phase: the clean square is
/// up and the cracked `█ █    █` pattern is NOT — this is exactly f1's c1 red.
#[test]
fn four_seconds_shows_clean_square_not_cracked() {
    let mut m = machine();
    let mut keys = [false; 16];
    for f in 0..=240 {
        press_w(&mut keys, f);
        m.frame(&keys).unwrap();
    }
    let rows = half_rows(&m);
    assert!(
        rows.iter().any(|r| r.contains("█    █")),
        "clean square absent from the 4 s play screen"
    );
    assert!(
        !rows.iter().any(|r| r.contains("█ █    █")),
        "cracked pattern present at 4 s — f1's c1 would be non-empty"
    );
}

/// Across the whole run the cracked pattern is the death freeze and nothing
/// else: every hit sits at framebuffer column 59 and none occurs before the
/// game is over. Column invariant 59 => f1's c1 != c2 can never hold; first
/// hit past frame 900 => the pattern cannot be on screen at 4 s while f2's
/// 12 s liveness leg still requires the game alive.
#[test]
fn cracked_pattern_is_death_freeze_column_59_only() {
    let mut m = machine();
    let mut keys = [false; 16];
    let mut hits: Vec<(u32, usize, usize)> = vec![];
    for f in 0..1100 {
        press_w(&mut keys, f);
        m.frame(&keys).unwrap();
        for (r, c) in pattern_hits(&half_rows(&m)) {
            hits.push((f, r, c));
        }
    }
    assert!(
        !hits.is_empty(),
        "death freeze never reached in 1100 frames"
    );
    let first = hits[0].0;
    assert!(
        first > 900,
        "cracked pattern rendered during play at frame {first}"
    );
    let off: Vec<&(u32, usize, usize)> = hits.iter().filter(|h| h.2 != 59).collect();
    assert!(
        off.is_empty(),
        "pattern at a column other than 59 breaks the c1==c2 invariant: {off:?}"
    );
}
