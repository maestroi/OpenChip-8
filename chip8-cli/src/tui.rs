//! Thinnest TUI: run a ROM, draw the framebuffer in half-block characters, Esc/q quits.

use std::io::{Read, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use chip8_core::keys::Keys;
use chip8_core::Machine;
use crossterm::cursor::{Hide, Show};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen,
};

use crate::profile;

/// Keyboard -> hex key index (GOAL keypad: 1234 / QWER / ASDF / ZXCv = 1 2 3 C / ... / A 0 B F).
fn key_index(b: u8) -> Option<usize> {
    let c = b.to_ascii_lowercase();
    match c {
        b'1' => Some(0),
        b'2' => Some(1),
        b'3' => Some(2),
        b'4' => Some(3),
        b'q' => Some(4),
        b'w' => Some(5),
        b'e' => Some(6),
        b'r' => Some(7),
        b'a' => Some(8),
        b's' => Some(9),
        b'd' => Some(10),
        b'f' => Some(11),
        b'z' => Some(12),
        b'x' => Some(13),
        b'c' => Some(14),
        b'v' => Some(15),
        _ => None,
    }
}

pub fn run_tui(rom: &std::path::Path) -> Result<(), String> {
    let bytes = std::fs::read(rom).map_err(|e| format!("cannot read {}: {e}", rom.display()))?;
    let prof = profile::for_rom(&rom.file_name().unwrap_or_default().to_string_lossy());
    let mut machine = Machine::new(&bytes, prof.settings())
        .map_err(|e| format!("bad rom {}: {e:?}", rom.display()))?;
    machine.set_tickrate(prof.instrs_per_frame);

    enable_raw_mode().map_err(|e| format!("raw mode: {e}"))?;
    let result = run_loop(&mut machine, rom);
    // Restore the terminal exactly, whatever happened.
    let _ = execute!(
        std::io::stdout(),
        Clear(ClearType::All),
        LeaveAlternateScreen,
        Show
    );
    let _ = disable_raw_mode();
    result
}

fn run_loop(machine: &mut Machine, rom: &std::path::Path) -> Result<(), String> {
    let mut out = std::io::stdout();
    execute!(out, EnterAlternateScreen, Hide).map_err(|e| e.to_string())?;

    // Keys arrive as raw bytes on a reader thread; main thread owns the frame loop.
    let (tx, rx) = mpsc::channel::<u8>();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin();
        let mut buf = [0u8; 64];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    for &b in &buf[..n] {
                        if tx.send(b).is_err() {
                            return;
                        }
                    }
                }
            }
        }
    });

    let mut keys = Keys::new();
    let start = Instant::now();
    let frame_period = Duration::from_micros(1_000_000 / 60);
    let mut last = Instant::now();
    loop {
        // Input: Esc or q quits; key bytes toggle the 16-key state.
        while let Ok(b) = rx.try_recv() {
            if b == 0x1b || b == b'q' || b == b'Q' {
                return Ok(());
            }
            if let Some(idx) = key_index(b) {
                keys.press(idx, start.elapsed().as_millis());
            }
        }
        let state = keys.auto_release(start.elapsed().as_millis());
        machine
            .frame(&state)
            .map_err(|h| format!("halted: {h:?}"))?;

        if last.elapsed() >= frame_period {
            render(&mut out, machine.display(), rom)?;
            last = Instant::now();
        } else {
            std::thread::sleep(Duration::from_micros(200));
        }
    }
}

/// Draw the framebuffer as half-blocks (two pixels per cell) plus one status line.
fn render(
    out: &mut std::io::Stdout,
    display: &chip8_core::Display,
    rom: &std::path::Path,
) -> Result<(), String> {
    let name = rom.file_name().unwrap_or_default().to_string_lossy();
    let mut s = String::with_capacity(4096);
    s.push_str("\x1b[H");
    for y in (0..display.height()).step_by(2) {
        for x in 0..display.width() {
            let top = display.get(x, y);
            let bottom = display.get(x, y + 1);
            s.push(match (top, bottom) {
                (true, true) => '\u{2588}',  // █
                (true, false) => '\u{2580}', // ▀
                (false, true) => '\u{2584}', // ▄
                (false, false) => ' ',
            });
        }
        s.push('\n');
    }
    s.push_str(&format!("\r\n{name}  |  Esc or q to quit\x1b[K\n"));
    write!(out, "{s}").map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}
