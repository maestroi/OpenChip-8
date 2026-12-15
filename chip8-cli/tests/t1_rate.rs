//! T1 (PLAN: "Super Square crawls in the TUI") — the Super Square play-rate
//! gate, red-first until the fix lands.
//!
//! GOAL documents the rate from outside the build: Super Square runs at 500
//! instructions per frame (programs.json `tickrate: 500`, GOAL.md line 38)
//! with the delay/sound timers at 60 Hz (GOAL.md line 39: "Timers (delay,
//! sound) tick at 60 Hz"), i.e. the hardware once-per-frame delay-timer tick.
//! The ROM paces its whole game loop off that timer (`sync` waits for
//! `dt == 0`, supersquare.8o), so dividing the tick (the profile's old
//! `timer_div: 5`) divides the entire game and makes the square/blocks crawl
//! at 1/5 speed — the reported bug. These tests pin the played machine to
//! GOAL's documented rate: red on the old `timer_div: 5` profile, green once
//! the profile runs the hardware tick.
//!
//! `goal_reference_ppms` also emits the headless reference screenshots
//! checks/t1.sh compares the TUI capture against, built at GOAL's documented
//! rate (not the profile's own output); it is a no-op unless the check sets
//! `T1_REF_DIR`, so a plain `cargo test` stays clean.

use chip8_cli::{headless::write_ppm, profile};
use chip8_core::{Machine, Settings};
use std::path::PathBuf;

fn rom() -> Vec<u8> {
    std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../roms/supersquare.ch8"))
        .expect("roms/supersquare.ch8 readable")
}

/// GOAL's documented Super Square rate, built from the outside (programs.json
/// tickrate 500, GOAL line 39 timers at 60 Hz = once-per-frame tick, shift VY
/// per programs.json shiftQuirks false) — NOT the profile's own settings.
fn goal_machine() -> Machine {
    let mut m = Machine::new(
        &rom(),
        Settings {
            shift_vy: true,
            ..Settings::default()
        },
    )
    .expect("rom loads");
    m.set_tickrate(500);
    m
}

/// The machine the CLI actually plays Super Square with: the per-ROM profile.
fn profile_machine() -> Machine {
    let prof = profile::for_rom("supersquare.ch8");
    let mut m = Machine::new(&rom(), prof.settings()).expect("rom loads");
    m.set_tickrate(prof.instrs_per_frame);
    m
}

fn screen(m: &Machine) -> Vec<u8> {
    let d = m.display();
    let (w, h) = (d.width(), d.height());
    let mut row = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            row[y * w + x] = d.get(x, y) as u8;
        }
    }
    row
}

/// Run `frames` 60 Hz frames with the W-start script (W at f10, released f15,
/// the same tap supersquare_alive uses) — identical input for both machines.
fn run(m: &mut Machine, frames: u32) {
    let mut keys = [false; 16];
    for f in 0..frames {
        if f == 10 {
            keys[5] = true;
        }
        if f == 15 {
            keys[5] = false;
        }
        m.frame(&keys).expect("no halt");
    }
}

#[test]
fn profile_plays_at_the_goal_documented_rate() {
    // Both machines get the identical W-start script; ~2 s of play in (frame
    // 120) the profile machine must show exactly what GOAL's documented rate
    // shows. The old timer_div-5 profile lags 5x behind here — the crawl — so
    // this is red on the pre-fix build and green once the profile runs the
    // hardware once-per-frame timer tick.
    let mut goal = goal_machine();
    let mut prof = profile_machine();
    run(&mut goal, 120);
    run(&mut prof, 120);
    assert_eq!(
        screen(&goal),
        screen(&prof),
        "the Super Square profile does not play at GOAL's documented rate \
         (60 Hz frames x 500 instr/frame, timers at 60 Hz): the TUI capture \
         would crawl behind the reference"
    );
}

#[test]
fn goal_reference_ppms() {
    // Reference screenshots for checks/t1.sh at GOAL's documented rate, so the
    // check compares the TUI against a reference built outside the build.
    // No-op unless the check sets T1_REF_DIR (keeps a plain `cargo test` clean).
    let Ok(dir) = std::env::var("T1_REF_DIR") else {
        return;
    };
    let frames: Vec<u32> = std::env::var("T1_REF_FRAMES")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("ref dir");
    // W-start script parameters (defaults match supersquare_alive's tap):
    // T1_REF_W = press frame, T1_REF_HOLD = frames the key stays down.
    let w_press: u32 = std::env::var("T1_REF_W")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);
    let hold: u32 = std::env::var("T1_REF_HOLD")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let max = frames.iter().copied().max().unwrap_or(0);
    let mut m = goal_machine();
    let mut keys = [false; 16];
    for f in 0..=max {
        if f == w_press {
            keys[5] = true;
        }
        if f == w_press + hold {
            keys[5] = false;
        }
        m.frame(&keys).expect("no halt");
        if frames.contains(&f) {
            write_ppm(&dir.join(format!("ref_{f}.ppm")), m.display()).expect("write ppm");
        }
    }
}
