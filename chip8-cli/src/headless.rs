//! Headless mode: run N frames, write a PPM screenshot of the framebuffer.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use chip8_core::Machine;

use crate::profile;
use crate::tui::key_index;

/// One scripted key event: (frame, key index, pressed).
type KeyEvents = Vec<(u32, usize, bool)>;

/// Run `frames` 60 Hz frames of `rom`, optionally scripting keys, writing the
/// final framebuffer as a PPM and (with `wav`) the buzzer's pattern-buffer
/// output as a 16-bit mono WAV. `platform` is the CLI `--platform` override:
/// it wins over the per-ROM profile default (GOAL line 38).
pub fn run_headless(
    rom: &Path,
    frames: u32,
    keys_file: Option<&Path>,
    screenshot: Option<&Path>,
    platform: Option<profile::Platform>,
    wav: Option<&Path>,
) -> Result<(), String> {
    let events = match keys_file {
        Some(p) => parse_keys_script(p)?,
        None => Vec::new(),
    };
    let bytes = std::fs::read(rom).map_err(|e| format!("cannot read {}: {e}", rom.display()))?;
    let profile = profile::for_rom_override(&rom_name(rom), platform);
    let mut machine = Machine::new(&bytes, profile.settings())
        .map_err(|e| format!("bad rom {}: {e:?}", rom.display()))?;
    machine.set_tickrate(profile.instrs_per_frame);
    if wav.is_some() {
        machine.set_audio_capture(true);
    }
    let mut keys = [false; 16];
    for f in 0..frames {
        // Events for this frame apply before the frame runs; keys stay held
        // until their release event (the script is explicit, no auto-release).
        for &(ef, idx, down) in &events {
            if ef == f {
                keys[idx] = down;
            }
        }
        machine.frame(&keys).map_err(|h| format!("halted: {h:?}"))?;
    }
    if let Some(out) = wav {
        // The buzzer's pattern-buffer output at its playback rate (the WAV's
        // sample rate is 4000*2^((pitch-64)/48), the tone the spec example
        // measures); silence where the pattern buffer is zeroes.
        let samples = machine.take_audio();
        let rate = machine.cpu.audio.playback_rate();
        write_wav(out, &samples, rate).map_err(|e| format!("cannot write wav: {e}"))?;
    }
    if let Some(out) = screenshot {
        // The ROM's own palette when it has one (programs.json colours —
        // chickenScratch, and checks/xo4.sh runs it under --platform
        // xochip, so the palette survives the override); else the platform
        // default (GOAL line 27's greys for XO-CHIP, white on black).
        let res = match profile.colors {
            Some(c) => write_ppm_palette(out, machine.display(), c),
            None if profile.platform == profile::Platform::Xochip => {
                write_ppm_xochip(out, machine.display())
            }
            None => write_ppm(out, machine.display()),
        };
        res.map_err(|e| format!("cannot write screenshot: {e}"))?;
    }
    Ok(())
}

/// Parse a `--keys` script (GOAL: "frame number, keyboard key, press/release"):
/// one event per line, `<frame> <key> press|release`; blank lines are skipped.
fn parse_keys_script(path: &Path) -> Result<KeyEvents, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut events = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split_whitespace();
        let frame: u32 = fields
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| format!("keys line {}: frame number", i + 1))?;
        let key = fields
            .next()
            .ok_or_else(|| format!("keys line {}: keyboard key", i + 1))?;
        let kb = key.as_bytes();
        if kb.len() != 1 {
            return Err(format!(
                "keys line {}: keyboard key must be one character: {key:?}",
                i + 1
            ));
        }
        let idx =
            key_index(kb[0]).ok_or_else(|| format!("keys line {}: unknown key {key:?}", i + 1))?;
        let action = fields
            .next()
            .ok_or_else(|| format!("keys line {}: press or release", i + 1))?;
        let down = match action {
            "press" => true,
            "release" => false,
            _ => {
                return Err(format!(
                    "keys line {}: press or release, got {action:?}",
                    i + 1
                ))
            }
        };
        if fields.next().is_some() {
            return Err(format!("keys line {}: too many fields", i + 1));
        }
        events.push((frame, idx, down));
    }
    Ok(events)
}

fn rom_name(rom: &Path) -> String {
    rom.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// WAV (RIFF/WAVE, PCM) writer: 16-bit mono at `rate` Hz, one little-endian
/// i16 per sample — GOAL line 44's "the WAV writer is a few lines of std".
fn write_wav(path: &Path, samples: &[i16], rate: f64) -> std::io::Result<()> {
    let rate = rate.round() as u32;
    let data_len = (samples.len() * 2) as u32;
    let mut buf = Vec::with_capacity(46 + data_len as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_len).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // mono
    buf.extend_from_slice(&rate.to_le_bytes());
    buf.extend_from_slice(&(rate * 2).to_le_bytes()); // byte rate
    buf.extend_from_slice(&2u16.to_le_bytes()); // block align
    buf.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(path, buf)
}

/// PPM (P6, binary) writer: header + one RGB triple per pixel, white on black.
pub fn write_ppm(path: &Path, display: &chip8_core::Display) -> std::io::Result<()> {
    write_ppm_mapped(path, display, &|p1, p2| {
        if p1 || p2 {
            [255, 255, 255]
        } else {
            [0, 0, 0]
        }
    })
}

/// XO-CHIP screenshot: the GOAL line 27 grey palette for unknown XO-CHIP
/// ROMs — background black, plane 1 light grey, plane 2 dark grey, both
/// planes white. The exact greys are the implementation's choice (the spec
/// leaves colours to the implementation).
pub fn write_ppm_xochip(path: &Path, display: &chip8_core::Display) -> std::io::Result<()> {
    write_ppm_mapped(path, display, &|p1, p2| match (p1, p2) {
        (true, true) => [255, 255, 255],
        (true, false) => [170, 170, 170],
        (false, true) => [85, 85, 85],
        (false, false) => [0, 0, 0],
    })
}

/// A ROM's own palette (programs.json colours): background where both planes
/// are blank, fill on plane 1, fill 2 on plane 2, blend where both are lit.
pub fn write_ppm_palette(
    path: &Path,
    display: &chip8_core::Display,
    c: profile::Colors,
) -> std::io::Result<()> {
    write_ppm_mapped(path, display, &|p1, p2| match (p1, p2) {
        (true, true) => c.blend,
        (true, false) => c.fill,
        (false, true) => c.fill2,
        (false, false) => c.bg,
    })
}

fn write_ppm_mapped(
    path: &Path,
    display: &chip8_core::Display,
    colour: &dyn Fn(bool, bool) -> [u8; 3],
) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    writeln!(file, "P6\n{} {}\n255", display.width(), display.height())?;
    let mut buf = Vec::with_capacity(display.width() * display.height() * 3);
    for y in 0..display.height() {
        for x in 0..display.width() {
            let px = colour(display.get(x, y), display.get_plane(1, x, y));
            buf.extend_from_slice(&px);
        }
    }
    file.write_all(&buf)
}
