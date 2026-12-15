//! M6 sound tests: `--wav out.wav` writes the buzzer's pattern-buffer output
//! as a 16-bit mono WAV. The vector is the spec example (XO-ChipSpecification.md
//! "Audio", assembled exactly as checks/xo6.sh does): pattern `00 00 FF FF` x4
//! at 0x280, pitch 247 -> playback rate 4000*2^((247-64)/48) = 56200.06 Hz,
//! 32-sample pattern period -> 1756.25 Hz tone, measured here by zero crossings
//! (the same measurement checks/xo6.sh makes from the WAV with python's wave).

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_chip8-cli");

/// The spec example as a test vector: 0x200: A280 F002 60F7 F03A 607F F018
/// 120C (I := 0x280; audio := mem[I..]; V0 := 247; pitch := V0; V0 := 127;
/// st := V0 — F018 is the sound timer, Octo: `case 0x18: buzzTimer(st)`;
/// F015 is the delay timer), pattern 00 00 FF FF x4 at 0x280.
fn spec_beep_rom() -> PathBuf {
    let dir = std::env::temp_dir().join("xo6-wav-test");
    std::fs::create_dir_all(&dir).unwrap();
    let mut rom = vec![0u8; 0x90];
    let code = [
        0xA2, 0x80, 0xF0, 0x02, 0x60, 0xF7, 0xF0, 0x3A, 0x60, 0x7F, 0xF0, 0x18, 0x12, 0x0C,
    ];
    rom[..code.len()].copy_from_slice(&code);
    for i in 0..4 {
        rom[0x80 + i * 4..0x80 + i * 4 + 4].copy_from_slice(&[0x00, 0x00, 0xFF, 0xFF]);
    }
    let path = dir.join("spec-beep.ch8");
    std::fs::write(&path, rom).unwrap();
    path
}

/// A WAV read back with a minimal stdlib-only reader (channels / sample width
/// / rate / 16-bit samples), independent of the writer's code.
struct Wav {
    channels: u16,
    width: u16,
    rate: u32,
    samples: Vec<i16>,
}

fn read_wav(path: &Path) -> Wav {
    let b = std::fs::read(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    assert!(b.starts_with(b"RIFF"), "not a RIFF file");
    assert_eq!(&b[8..12], b"WAVE", "not a WAVE file");
    let mut i = 12;
    let mut fmt: Option<(u16, u32, u16)> = None; // (channels, rate, bits)
    let mut data: Option<(usize, usize)> = None; // (offset, len)
    while i + 8 <= b.len() {
        let id = &b[i..i + 4];
        let len = u32::from_le_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
        match id {
            b"fmt " => {
                let channels = u16::from_le_bytes(b[i + 10..i + 12].try_into().unwrap());
                let rate = u32::from_le_bytes(b[i + 12..i + 16].try_into().unwrap());
                let bits = u16::from_le_bytes(b[i + 22..i + 24].try_into().unwrap());
                fmt = Some((channels, rate, bits));
            }
            b"data" => data = Some((i + 8, len)),
            _ => {}
        }
        i += 8 + len + (len % 2);
    }
    let (channels, rate, bits) = fmt.expect("no fmt chunk");
    let (off, len) = data.expect("no data chunk");
    assert_eq!(bits, 16, "sample width {bits} bits, want 16");
    let samples = b[off..off + len]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| i16::from_le_bytes(*c))
        .collect();
    Wav {
        channels,
        width: bits / 8,
        rate,
        samples,
    }
}

/// Tone frequency in Hz by zero crossings over the sounding span (the same
/// estimator checks/xo6.sh applies to the WAV).
fn tone_freq(w: &Wav) -> f64 {
    let peak = w.samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
    let thr = peak / 2;
    let on: Vec<usize> = (0..w.samples.len())
        .filter(|&i| w.samples[i].unsigned_abs() >= thr)
        .collect();
    let (start, end) = (*on.first().unwrap(), *on.last().unwrap());
    let dur = (end - start + 1) as f64 / w.rate as f64;
    let cross = (start..end)
        .filter(|&i| (w.samples[i] < 0) != (w.samples[i + 1] < 0))
        .count();
    cross as f64 / 2.0 / dur
}

#[test]
fn wav_is_16bit_mono_and_measures_the_spec_tone() {
    let rom = spec_beep_rom();
    let wav = std::env::temp_dir().join("xo6-wav-test/out.wav");
    let _ = std::fs::remove_file(&wav);
    let out = Command::new(BIN)
        .args([
            "--headless",
            "--frames",
            "240",
            "--platform",
            "xochip",
            "--wav",
        ])
        .arg(&wav)
        .arg(&rom)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "--wav run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let w = read_wav(&wav);
    assert_eq!(
        w.channels, 1,
        "WAV has {} channels, want 1 (mono)",
        w.channels
    );
    assert_eq!(w.width, 2, "sample width {} bytes, want 2", w.width);
    // 4000*2^((247-64)/48) = 56200.06 Hz
    assert!(
        (w.rate as f64 - 56200.06).abs() <= 1.0,
        "WAV rate {} Hz, want 56200.06 +/-1",
        w.rate
    );
    assert!(!w.samples.is_empty(), "WAV is empty");
    let peak = w.samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
    assert!(peak > 0, "WAV is silent");
    // the 32-sample-period pattern at 56200.06 Hz sounds 1756.25 Hz +/-1%
    let freq = tone_freq(&w);
    assert!(
        (freq - 1756.25).abs() <= 0.01 * 1756.25,
        "measured {freq:.2} Hz, want 1756.25 +/-1%"
    );
    // st = 127 -> ~2.1 s of buzzer, not the whole 240-frame run
    let dur = w.samples.len() as f64 / w.rate as f64;
    assert!((0.5..=2.5).contains(&dur), "sounding {dur:.2} s, want ~2.1");
}
