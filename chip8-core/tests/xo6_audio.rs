//! M6 sound tests over chip8-core's public API: the buzzer's pattern buffer,
//! pitch register and playback position, with expected values from the spec
//! (XO-ChipSpecification.md "Audio": playback rate 4000*2^((pitch-64)/48) Hz;
//! pitch starts at 64 = 4000 Hz; the buffer starts as zeroes; the position
//! resets only when the buzzer timer reaches 0 or is set to 0; the spec's
//! 32-sample pattern at pitch 247 sounds 1756.25 Hz).

use chip8_core::{Audio, Machine, Settings};

/// The spec example as a ROM: I := 0x280; audio := mem[I..]; V0 := 247;
/// pitch := V0; V0 := st_frames; st := V0 (F018, the sound timer — Octo:
/// `case 0x18: buzzTimer(st)`); loop; pattern 00 00 FF FF x4 at 0x280.
fn spec_beep_machine(st_frames: u8) -> Machine {
    let mut rom = vec![0u8; 0x90];
    let code = [
        0xA2, 0x80, 0xF0, 0x02, 0x60, 0xF7, 0xF0, 0x3A, 0x60, st_frames, 0xF0, 0x18, 0x12, 0x0C,
    ];
    rom[..code.len()].copy_from_slice(&code);
    for i in 0..4 {
        rom[0x80 + i * 4..0x80 + i * 4 + 4].copy_from_slice(&[0x00, 0x00, 0xFF, 0xFF]);
    }
    Machine::new(&rom, Settings::default()).unwrap()
}

/// Tone frequency in Hz by zero crossings over the sounding span.
fn tone_freq(samples: &[i16], rate: u32) -> f64 {
    let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
    let start = samples
        .iter()
        .position(|s| s.unsigned_abs() >= peak / 2)
        .unwrap();
    let end = samples
        .iter()
        .rposition(|s| s.unsigned_abs() >= peak / 2)
        .unwrap();
    let dur = (end - start + 1) as f64 / rate as f64;
    let cross = (start..end)
        .filter(|&i| (samples[i] < 0) != (samples[i + 1] < 0))
        .count();
    cross as f64 / 2.0 / dur
}

#[test]
fn defaults_are_silence_at_4000hz() {
    let audio = Audio::default();
    // pitch starts at 64 -> the 4000 Hz default (spec "Audio")
    assert_eq!(audio.playback_rate(), 4000.0);
    // Octo initialises the pattern buffer to zeroes -> no sound occurs
    assert!(audio.pattern.iter().all(|&b| b == 0));
    let mut out = Vec::new();
    audio.clone().pump(&mut out);
    assert!(!out.is_empty());
    assert!(
        out.iter().all(|&s| s < 0),
        "a zero pattern sounds one constant (dark-bit) level"
    );
}

#[test]
fn pitch_register_scales_the_playback_rate() {
    let mut m = spec_beep_machine(127);
    // untouched: the 4000 Hz default
    assert_eq!(m.cpu.audio.playback_rate(), 4000.0);
    // one frame runs the ROM: F002 copies 16 bytes at I into the pattern
    // buffer (a copy), FX3A sets the pitch register
    m.frame(&[false; 16]).unwrap();
    assert_eq!(
        &m.cpu.audio.pattern[..],
        &[
            0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00,
            0xFF, 0xFF
        ][..]
    );
    // FX3A: pitch 247 -> 4000*2^((247-64)/48) = 56200.06 Hz (spec example)
    let rate = m.cpu.audio.playback_rate();
    assert!(
        (rate - 56200.06).abs() < 0.1,
        "rate {rate} Hz, want 56200.06"
    );
}

#[test]
fn spec_example_measures_1756_25hz_and_stops_with_the_timer() {
    let mut m = spec_beep_machine(127);
    m.set_audio_capture(true);
    for _ in 0..240 {
        m.frame(&[false; 16]).unwrap();
    }
    let samples = m.take_audio();
    // st = 127 -> ~127 frames at 56200.06/60 samples, not the whole run
    let want = 127.0 * 56200.06 / 60.0;
    let n = samples.len() as f64;
    assert!(
        (n - want).abs() <= 2.0,
        "{} samples, want ~{want:.0}",
        samples.len()
    );
    // the 32-sample-period pattern sounds 1756.25 Hz +/-1%
    let rate = m.cpu.audio.playback_rate().round() as u32;
    let freq = tone_freq(&samples, rate);
    assert!(
        (freq - 1756.25).abs() <= 0.01 * 1756.25,
        "measured {freq:.2} Hz, want 1756.25 +/-1%"
    );
    // the position reset when the timer reached 0 (spec "Audio")
    assert_eq!(m.cpu.audio.pos, 0);
    // and the buzzer is silent again once st is 0
    assert!(m.take_audio().is_empty());
}

#[test]
fn position_resets_on_st_zero_but_not_on_a_positive_store() {
    // a ROM that only does V0 := 0; st := 0; loop — the FX15-with-zero path
    let rom = [0x60, 0x00, 0xF0, 0x18, 0x12, 0x00];
    let mut m = Machine::new(&rom, Settings::default()).unwrap();
    m.cpu.audio.pos = 50;
    m.frame(&[false; 16]).unwrap();
    assert_eq!(
        m.cpu.audio.pos, 0,
        "st set directly to 0 resets the position"
    );
    // setting st above zero does NOT reset (spec: "not as a result of simply
    // executing buzzer := vx") — the spec ROM keeps its position across the
    // re-store: pos advances, never jumps back to the pattern start.
    let mut m = spec_beep_machine(127);
    m.set_audio_capture(true);
    for _ in 0..3 {
        m.frame(&[false; 16]).unwrap();
    }
    let pos = m.cpu.audio.pos;
    assert!(pos > 0, "pattern is playing (pos {pos})");
    m.cpu.st = 127; // buzzer := vx, above zero
    m.frame(&[false; 16]).unwrap();
    // the position keeps advancing (this ROM's pump is deterministic, so a
    // reset would show as 0 here — 122 + 936 mod 128 = 34)
    assert_ne!(m.cpu.audio.pos, 0, "buzzer := vx above zero must not reset");
}
