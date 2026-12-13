//! Headless mode: run N frames, write a PPM screenshot of the framebuffer.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use chip8_core::Machine;

use crate::profile;

/// Run `frames` 60 Hz frames of `rom`, optionally writing the final framebuffer as a PPM.
pub fn run_headless(
    rom: &Path,
    frames: u32,
    keys_file: Option<&Path>,
    screenshot: Option<&Path>,
) -> Result<(), String> {
    if keys_file.is_some() {
        return Err("--keys script support lands in M4".to_string());
    }
    let bytes = std::fs::read(rom).map_err(|e| format!("cannot read {}: {e}", rom.display()))?;
    let mut machine = Machine::new(&bytes, profile::for_rom(&rom_name(rom)).settings())
        .map_err(|e| format!("bad rom {}: {e:?}", rom.display()))?;
    machine.set_tickrate(profile::for_rom(&rom_name(rom)).instrs_per_frame);
    let keys = [false; 16];
    for _ in 0..frames {
        machine.frame(&keys).map_err(|h| format!("halted: {h:?}"))?;
    }
    if let Some(out) = screenshot {
        write_ppm(out, machine.display()).map_err(|e| format!("cannot write screenshot: {e}"))?;
    }
    Ok(())
}

fn rom_name(rom: &Path) -> String {
    rom.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// PPM (P6, binary) writer: header + one RGB triple per pixel, white on black.
pub fn write_ppm(path: &Path, display: &chip8_core::Display) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    writeln!(file, "P6\n{} {}\n255", display.width(), display.height())?;
    let mut buf = Vec::with_capacity(display.width() * display.height() * 3);
    for y in 0..display.height() {
        for x in 0..display.width() {
            let v = if display.get(x, y) { 255 } else { 0 };
            buf.extend_from_slice(&[v, v, v]);
        }
    }
    file.write_all(&buf)
}
