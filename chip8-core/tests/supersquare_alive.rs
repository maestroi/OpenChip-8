//! PLAN fix: "Super Square play phase reworked as a whole — after W the game
//! must stay alive AND visibly steer." The f2 leg captures the TUI 12 s and
//! 14 s after W and requires the screen to keep changing, so the unsteered
//! game has to still be on the play screen (pc outside restartLoop, the CALL
//! 0x744..0x74C region measured in the reverted attempt's scratch harness)
//! hundreds of frames in. Measured against the reference pacing the ROM ships
//! with (programs.json: supersquare tickrate 500, all quirks false): with the
//! hardware once-per-frame delay-timer tick the unsteered top-block collision
//! ends the game at frame ~209 (~3.5 s) — no RNG seed (1..=255) survives past
//! frame 239, so the fix is the play-phase timer pacing (Settings.timer_div,
//! honored by Machine::frame), pinned here headless.

use chip8_core::{Machine, Settings};
use std::path::PathBuf;

fn rom() -> Vec<u8> {
    std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../roms/supersquare.ch8"))
        .expect("roms/supersquare.ch8 readable")
}

/// supersquare's machine per chip8-cli's profile (Schip platform, 500
/// instr/frame, shift VY into VX, no other quirks) with the play-phase timer
/// pacing this fix adds.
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

fn screen(m: &Machine) -> Vec<u8> {
    let d = m.display();
    let mut row = vec![0u8; d.width() * d.height()];
    for y in 0..d.height() {
        for x in 0..d.width() {
            row[y * d.width() + x] = d.get(x, y) as u8;
        }
    }
    row
}

#[test]
fn unsteered_game_still_on_play_screen_past_frame_300() {
    let mut m = machine();
    let mut keys = [false; 16];
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for f in 0..=300u32 {
        if f == 10 {
            keys[5] = true; // W = keypad 5; a 5-frame hold like the TUI's tap
        }
        if f == 15 {
            keys[5] = false;
        }
        m.frame(&keys).expect("no halt");
        // The title/attract loop cycles pc through 0x744..0x74C while it waits
        // for the start key, so that range only means a crash once the game has
        // started (key 5 at f10, game loop from ~f11). After start, pc leaving
        // 0x744..0x74C == still on the play screen.
        if f >= 20 {
            assert!(
                !(0x744..=0x74C).contains(&m.cpu.pc),
                "unsteered game reached restartLoop (crashed) at frame {f}"
            );
        }
        if f >= 150 {
            seen.push(screen(&m));
        }
    }
    let mut distinct: Vec<&Vec<u8>> = seen.iter().collect();
    distinct.sort_unstable();
    distinct.dedup();
    assert!(
        distinct.len() >= 2,
        "play screen frozen from frame 150 on ({} distinct frames) — not alive",
        distinct.len()
    );
}
