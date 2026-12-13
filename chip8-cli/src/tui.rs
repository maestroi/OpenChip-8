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

/// Keyboard -> hex key index: the COSMAC VIP map, GOAL "one map everywhere"
/// (1234/QWER/ASDF/ZXCV = 123C/456D/789E/A0BF, lower and upper case).
/// Shared with the --keys script parser in headless.rs: one map everywhere.
pub(crate) fn key_index(b: u8) -> Option<usize> {
    let c = b.to_ascii_lowercase();
    match c {
        b'1' => Some(1),
        b'2' => Some(2),
        b'3' => Some(3),
        b'4' => Some(0xC),
        b'q' => Some(4),
        b'w' => Some(5),
        b'e' => Some(6),
        b'r' => Some(0xD),
        b'a' => Some(7),
        b's' => Some(8),
        b'd' => Some(9),
        b'f' => Some(0xE),
        b'z' => Some(0xA),
        b'x' => Some(0),
        b'c' => Some(0xB),
        b'v' => Some(0xF),
        _ => None,
    }
}

/// Quit detection over stdin bytes: the real ESC byte, q/Q, and the literal
/// text `\x1b` (what a POSIX shell's printf emits for '\x1b', e.g. dash, where
/// scripted input `printf '\x1b' | ...` arrives as the four characters).
pub struct QuitScanner {
    tail: Vec<u8>, // last 3 bytes seen, so a sequence split across reads completes
}

const LITERAL_ESC: &[u8] = b"\\x1b";

impl QuitScanner {
    pub fn new() -> Self {
        QuitScanner { tail: Vec::new() }
    }

    /// Feed received bytes; true once a quit is requested.
    pub fn feed(&mut self, bytes: &[u8]) -> bool {
        self.tail.extend_from_slice(bytes);
        let all = self.tail.as_slice();
        let quit = all.contains(&0x1b)
            || all.contains(&b'q')
            || all.contains(&b'Q')
            || all.windows(LITERAL_ESC.len()).any(|w| w == LITERAL_ESC);
        if self.tail.len() > LITERAL_ESC.len() - 1 {
            self.tail.drain(..self.tail.len() - (LITERAL_ESC.len() - 1));
        }
        quit
    }
}

impl Default for QuitScanner {
    fn default() -> Self {
        Self::new()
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

    // Keys arrive as raw byte chunks on a reader thread; main thread owns the frame loop.
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin();
        let mut buf = [0u8; 64];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        return;
                    }
                }
            }
        }
    });

    let mut keys = Keys::new();
    let mut quit_scan = QuitScanner::new();
    let start = Instant::now();
    let frame_period = Duration::from_micros(1_000_000 / 60);
    let mut last = Instant::now();
    loop {
        // Input: Esc/q (or literal `\x1b` text) quits; key bytes toggle the 16-key state.
        while let Ok(chunk) = rx.try_recv() {
            if quit_scan.feed(&chunk) {
                return Ok(());
            }
            for &b in &chunk {
                if let Some(idx) = key_index(b) {
                    keys.press(idx, start.elapsed().as_millis());
                }
            }
        }
        let state = keys.auto_release(start.elapsed().as_millis());
        machine
            .frame(&state)
            .map_err(|h| format!("halted: {h:?}"))?;

        if last.elapsed() >= frame_period {
            // Beep marker: the status line shows ♪ beep while the sound timer
            // runs (GOAL M4); st is the machine's sound timer, sampled at render.
            render(&mut out, machine.display(), rom, machine.cpu.st > 0)?;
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
    beep: bool,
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
        s.push('\r'); // reset the column: raw mode has no ONLCR, bare '\n' drifts right
        s.push('\n');
    }
    if beep {
        s.push_str(&format!(
            "\r\n{name}  |  ♪ beep  |  Esc or q to quit\x1b[K\r\n"
        ));
    } else {
        s.push_str(&format!("\r\n{name}  |  Esc or q to quit\x1b[K\r\n"));
    }
    write!(out, "{s}").map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}
