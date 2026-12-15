//! TUI: no-args opens the full-screen ROM list; arrows + Enter play a game
//! drawn in half-blocks, centred, with one status line (ROM name, the game's
//! keys, `P pause  Esc back/quit`, `♪ beep` while the sound timer runs, and
//! `score: N` for ROMs whose profile names a score byte).
//! GOAL: Esc returns to the list; Esc in the list (or `q`) quits and leaves
//! the terminal exactly as it was (cursor visible, echo on).

use std::io::{Read, Write};
use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, Instant};

use chip8_core::keys::Keys;
use chip8_core::Machine;
use crossterm::cursor::{Hide, Show};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, size, Clear, ClearType, EnterAlternateScreen,
    LeaveAlternateScreen,
};

use crate::profile;

/// Keyboard -> hex key index: the COSMAC VIP map, GOAL "one map everywhere"
/// (1234/QWER/ASDF/ZXCV = 123C/456D/789E/A0BF, lower and upper case).
/// Shared with the --keys script parser in headless.rs: one map everywhere.
/// `q` is the quit key (claimed before key_index), so hex 4 is only reachable
/// through --keys scripts.
pub(crate) fn key_index(b: u8) -> Option<usize> {
    let c = b.to_ascii_lowercase();
    match c {
        b'1' => Some(1),
        b'2' => Some(2),
        b'3' => Some(3),
        b'4' => Some(0xC),
        // The VIP hex keypad's digit-labelled keys 5..9 index themselves
        // (programs.json "Key 6 starts it. Keys 5 7 8 9 move" = E/W/A/S/D;
        // checks/xo4.sh scripts them through --keys).
        b'5' => Some(5),
        b'6' => Some(6),
        b'7' => Some(7),
        b'8' => Some(8),
        b'9' => Some(9),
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

/// The games in roms/, in plan order (M7–M10, then Chicken Scratch for M4's
/// XO-CHIP milestone): titles and platforms for the list; the how-to keys
/// come from the per-ROM profile (one map).
struct GameEntry {
    file: &'static str,
    title: &'static str,
    platform: &'static str,
}

const GAMES: &[GameEntry] = &[
    GameEntry {
        file: "br8kout.ch8",
        title: "Br8kout",
        platform: "CHIP-8",
    },
    GameEntry {
        file: "danm8ku.ch8",
        title: "Danm8ku",
        platform: "CHIP-8",
    },
    GameEntry {
        file: "supersquare.ch8",
        title: "Super Square",
        platform: "SUPER-CHIP",
    },
    GameEntry {
        file: "binding.ch8",
        title: "The Binding of COSMAC",
        platform: "SUPER-CHIP",
    },
    GameEntry {
        file: "chickenScratch.ch8",
        title: "Chicken Scratch",
        platform: "XO-CHIP",
    },
    GameEntry {
        file: "skyward.ch8",
        title: "Skyward",
        platform: "XO-CHIP",
    },
];

/// Control/game keys parsed out of raw stdin bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Up,
    Down,
    Enter,
    Esc,
    Quit,
    Pause,
    Key(usize),
}

/// Byte -> Nav for the keys that are not part of an escape sequence.
fn plain_nav(b: u8) -> Option<Nav> {
    match b {
        b'\r' | b'\n' => Some(Nav::Enter),
        b'q' | b'Q' => Some(Nav::Quit),
        b'p' | b'P' => Some(Nav::Pause),
        _ => key_index(b).map(Nav::Key),
    }
}

/// Escape-sequence-aware key parser: a lone 0x1b is Esc only once no further
/// byte arrives within ESC_TIMEOUT (arrows arrive as one chunk, `\x1b[A` etc.).
pub struct KeyParser {
    pending: Vec<u8>,
    since: Option<Instant>,
    lit: Vec<u8>, // recent bytes, for literal control-text detection
}

const ESC_TIMEOUT: Duration = Duration::from_millis(50);

/// tmux 3.4 has no key named `Return` — `send-keys Return` sends the LITERAL
/// text (measured 2026-12-13 with cat -v: 52 65 74 75 72 6e), the same class
/// as the literal `\x1b` text QuitScanner accepts. Treat it as Enter.
const LITERAL_RETURN: &[u8] = b"Return";

impl KeyParser {
    pub fn new() -> Self {
        KeyParser {
            pending: Vec::new(),
            since: None,
            lit: Vec::new(),
        }
    }

    pub fn feed(&mut self, bytes: &[u8], now: Instant) -> Vec<Nav> {
        let mut out = Vec::new();
        for &b in bytes {
            if self.pending.is_empty() {
                if b == 0x1b {
                    self.pending.push(b);
                    self.since = Some(now);
                    self.lit.clear();
                } else {
                    self.lit.push(b);
                    if self.lit.len() > LITERAL_RETURN.len() {
                        self.lit.drain(..self.lit.len() - LITERAL_RETURN.len());
                    }
                    if self.lit.ends_with(LITERAL_RETURN) {
                        self.lit.clear();
                        out.push(Nav::Enter);
                    } else if self.lit.ends_with(LITERAL_ESC) {
                        // The scripted-input artifact of a real ESC: dash's
                        // `printf '\x1b'` arrives as the literal text \x1b
                        // (QuitScanner's convention, m1_tui_quit.rs) — a quit
                        // request. A real 0x1b byte keeps the pending/Esc path.
                        self.lit.clear();
                        out.push(Nav::Quit);
                    } else if !LITERAL_RETURN.starts_with(self.lit.as_slice())
                        && !LITERAL_ESC.starts_with(self.lit.as_slice())
                    {
                        self.lit.clear();
                        if let Some(nav) = plain_nav(b) {
                            out.push(nav);
                        }
                    }
                    // else: the tail is a strict prefix of a literal — this
                    // byte may complete it, so map nothing yet.
                }
                continue;
            }
            if self.pending.len() == 1 {
                if b == b'[' {
                    self.pending.push(b);
                } else {
                    self.pending.clear();
                    self.since = None;
                }
                continue;
            }
            self.pending.clear();
            self.since = None;
            match b {
                b'A' => out.push(Nav::Up),
                b'B' => out.push(Nav::Down),
                _ => {} // C/D (left/right): unused by the list
            }
        }
        out
    }

    /// Resolve a held lone 0x1b into Esc once the timeout expires.
    fn tick(&mut self, now: Instant) -> Vec<Nav> {
        if self.pending.as_slice() == [0x1b] {
            if let Some(t) = self.since {
                if now.duration_since(t) >= ESC_TIMEOUT {
                    self.pending.clear();
                    self.since = None;
                    return vec![Nav::Esc];
                }
            }
        }
        Vec::new()
    }
}

impl Default for KeyParser {
    fn default() -> Self {
        Self::new()
    }
}

struct Game {
    machine: Machine,
    keys: Keys,
    name: String,
    start: Instant,
    paused: bool,
}

enum View {
    List { sel: usize },
    Game(Box<Game>),
}

/// The list's games live in roms/: resolve CWD-first, then relative to the
/// executable (target/<profile>/chip8-cli -> repo root), so the list works no
/// matter which directory launched it.
fn list_rom_path(file: &str) -> std::path::PathBuf {
    let cwd = std::path::Path::new("roms").join(file);
    if cwd.is_file() {
        return cwd;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(root) = exe
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
        {
            let p = root.join("roms").join(file);
            if p.is_file() {
                return p;
            }
        }
    }
    cwd
}

pub fn run_tui(rom: Option<&std::path::Path>) -> Result<(), String> {
    enable_raw_mode().map_err(|e| format!("raw mode: {e}"))?;
    let result = run_loop(rom);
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

fn new_game(path: &std::path::Path) -> Result<Game, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let prof = profile::for_rom(&path.file_name().unwrap_or_default().to_string_lossy());
    let mut machine = Machine::new(&bytes, prof.settings())
        .map_err(|e| format!("bad rom {}: {e:?}", path.display()))?;
    machine.set_tickrate(prof.instrs_per_frame);
    Ok(Game {
        machine,
        keys: Keys::new(),
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        start: Instant::now(),
        paused: false,
    })
}

fn run_loop(rom: Option<&std::path::Path>) -> Result<(), String> {
    let mut out = std::io::stdout();
    execute!(out, EnterAlternateScreen, Hide).map_err(|e| e.to_string())?;

    // Keys arrive as raw byte chunks on a reader thread; main thread owns the loop.
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin();
        let mut buf = [0u8; 64];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) | Err(_) => break, // stdin closed: sender drops, main loop quits
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        return;
                    }
                }
            }
        }
    });

    let mut view = match rom {
        Some(path) => View::Game(Box::new(new_game(path)?)),
        None => View::List { sel: 0 },
    };
    let mut parser = KeyParser::new();
    let mut last_size = (0u16, 0u16);
    let mut dirty = true;
    // Full-screen clear only on entry, size change or view switch — never
    // per frame (per-frame \e[2J is the flicker QA rejected, b90e680).
    let mut need_clear = true;
    let frame_period = Duration::from_micros(1_000_000 / 60);
    let mut last_render = Instant::now() - frame_period;
    let mut last_frame = Instant::now() - frame_period;

    'outer: loop {
        // Input: drain stdin, resolve a held lone ESC.
        let now = Instant::now();
        let mut navs = Vec::new();
        loop {
            match rx.try_recv() {
                Ok(chunk) => navs.extend(parser.feed(&chunk, now)),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break 'outer,
            }
        }
        navs.extend(parser.tick(now));

        let mut quit = false;
        let mut entered = None;
        match &mut view {
            View::List { sel } => {
                for nav in navs {
                    match nav {
                        Nav::Up => *sel = (*sel + GAMES.len() - 1) % GAMES.len(),
                        Nav::Down => *sel = (*sel + 1) % GAMES.len(),
                        Nav::Enter => {
                            entered = Some(list_rom_path(GAMES[*sel].file));
                            break;
                        }
                        Nav::Esc | Nav::Quit => quit = true,
                        _ => {}
                    }
                }
            }
            View::Game(game) => {
                let start_ms = game.start.elapsed().as_millis();
                for nav in navs {
                    match nav {
                        Nav::Esc => {
                            view = View::List { sel: 0 };
                            dirty = true;
                            need_clear = true;
                            break;
                        }
                        Nav::Quit => quit = true,
                        Nav::Pause => game.paused = !game.paused,
                        Nav::Key(idx) if !game.paused => game.keys.press(idx, start_ms),
                        _ => {}
                    }
                }
            }
        }
        if quit {
            break 'outer;
        }
        if let Some(path) = entered {
            view = View::Game(Box::new(new_game(&path)?));
            dirty = true;
            need_clear = true;
            continue;
        }

        // Terminal size: poll every pass so a mid-run resize redraws.
        let term = size()
            .ok()
            .filter(|(c, r)| *c > 0 && *r > 0)
            .unwrap_or((80, 24));
        if term != last_size {
            last_size = term;
            dirty = true;
            need_clear = true;
        }

        // Emulation: one frame period's tick per 60 Hz frame (GOAL: timers and
        // screen at 60 Hz), independent of how fast the loop spins; a stepped
        // frame marks the view dirty so the render below shows it.
        if let View::Game(game) = &mut view {
            if !game.paused && last_frame.elapsed() >= frame_period {
                let start_ms = game.start.elapsed().as_millis();
                let state = game.keys.frame_state(start_ms);
                game.machine
                    .frame(&state)
                    .map_err(|h| format!("halted: {h:?}"))?;
                // Deliver latched presses: feed the frame's key-scan
                // observations back so a tap made before the ROM polls the
                // keypad (Chicken Scratch's title) is released → pressed →
                // released exactly when the ROM scans. See keys.rs.
                game.keys.consume(
                    game.machine.cpu.key_reads,
                    game.machine.cpu.key_reads_pressed,
                );
                last_frame = Instant::now();
                dirty = true;
            }
        }

        if dirty || last_render.elapsed() >= frame_period {
            render(&mut out, &view, term, need_clear)?;
            need_clear = false;
            last_render = Instant::now();
            dirty = false;
        } else {
            std::thread::sleep(Duration::from_micros(200));
        }
    }
    Ok(())
}

/// Draw the current view: the list, the too-small message, or the centred
/// half-block picture plus one status line. Rows are positioned absolutely
/// and cleared to end-of-line, so frames overwrite in place with no drift;
/// `clear` adds the single full-screen clear, only on entry/size/view change.
fn render(
    out: &mut std::io::Stdout,
    view: &View,
    term: (u16, u16),
    clear: bool,
) -> Result<(), String> {
    let (cols, rows) = (term.0 as usize, term.1 as usize);
    let mut s = String::with_capacity(8192);
    if clear {
        s.push_str("\x1b[2J");
    }
    match view {
        View::List { sel } => render_list(&mut s, *sel),
        View::Game(game) => render_game(&mut s, game, cols, rows),
    }
    write!(out, "{s}").map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}

fn render_list(s: &mut String, sel: usize) {
    s.push_str("\x1b[1;1H  qwenchip-8 — CHIP-8 / SUPER-CHIP ROM list\x1b[K");
    s.push_str("\x1b[3;1H  COSMAC keypad: 1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F\x1b[K");
    for (i, g) in GAMES.iter().enumerate() {
        let marker = if i == sel { '>' } else { ' ' };
        let keys = profile::for_rom(g.file).keys;
        s.push_str(&format!(
            "\x1b[{};1H {} {:<24} {:<11} {keys}\x1b[K",
            5 + i,
            marker,
            g.title,
            g.platform
        ));
    }
    s.push_str(&format!(
        "\x1b[{};1H  Up/Down arrows + Enter plays — Esc or q quits\x1b[K",
        5 + GAMES.len() + 1
    ));
}

/// One pixel's terminal colour: the ROM's palette when it has one (both
/// planes lit = blend, plane 1 = fill, plane 2 = fill 2, blank = background),
/// else white on black (the pre-M4 look).
fn pixel_color(p1: bool, p2: bool, colors: Option<profile::Colors>) -> [u8; 3] {
    match colors {
        Some(c) => match (p1, p2) {
            (true, true) => c.blend,
            (true, false) => c.fill,
            (false, true) => c.fill2,
            (false, false) => c.bg,
        },
        None => {
            if p1 || p2 {
                [255, 255, 255]
            } else {
                [0, 0, 0]
            }
        }
    }
}

/// One 2x2-pixel cell in the narrow-hires mode: the quadrant-block glyph for
/// the mask's lit quadrants (bit 3 upper-left, 2 upper-right, 1 lower-left,
/// 0 lower-right); names verified against Unicode's quadrant chart.
fn quadrant_glyph(mask: usize) -> char {
    match mask {
        0b0000 => ' ',
        0b1000 => '\u{2598}', // ▘ upper left
        0b0100 => '\u{259d}', // ▝ upper right
        0b0010 => '\u{2596}', // ▖ lower left
        0b0001 => '\u{2597}', // ▗ lower right
        0b1100 => '\u{2580}', // ▀ upper half
        0b0011 => '\u{2584}', // ▄ lower half
        0b1010 => '\u{258c}', // ▌ left half
        0b0101 => '\u{2590}', // ▐ right half
        0b1001 => '\u{259a}', // ▚ upper-left + lower-right diagonal
        0b0110 => '\u{259e}', // ▞ upper-right + lower-left diagonal
        0b1110 => '\u{259b}', // ▛ all but lower-right
        0b1101 => '\u{259c}', // ▜ all but lower-left
        0b1011 => '\u{2599}', // ▙ all but upper-right
        0b0111 => '\u{259f}', // ▟ all but upper-left
        _ => '\u{2588}',      // █ full
    }
}

fn render_game(s: &mut String, game: &Game, cols: usize, rows: usize) {
    let display = &game.machine.display();
    let w = display.width();
    let h = display.height();
    // A hires (w > 64) picture is w/2 columns wide when each cell carries a
    // 2x2 pixel block (quadrant glyphs) — the fix item: the old 128-column
    // demand refused every standard SSH width. Lores (w = 64) keeps its 1:1
    // width; a hires terminal wide enough for 1:1 stays 1:1.
    let need_cols = if w > 64 { w / 2 } else { w };
    let need_rows = h / 2 + 1; // half-block rows + the status line
    if cols < need_cols || rows < need_rows {
        let r = rows / 2 + 1;
        s.push_str(&format!(
            "\x1b[{r};1Hterminal too small: need {need_cols}x{need_rows} \
             ({w}x{h} picture in half-blocks + status line)\x1b[K"
        ));
        return;
    }
    let half_rows = h / 2;
    // Centre on the width actually drawn: the wide path lays out `w` columns
    // 1:1, the narrow path `need_cols` (w/2) quadrant cells — centring both on
    // need_cols put the 1:1 picture at (cols - w/2)/2, off-centre and clipped
    // off the right edge (the t1-speed red: 150-col pane drew at x0 = 43, not
    // (150-128)/2 = 11).
    let wide = cols >= w;
    let x0 = (cols - if wide { w } else { need_cols }) / 2;
    let y0 = ((rows - 1) - half_rows) / 2;
    // 24-bit colour per cell (GOAL line 6): the ROM's palette when it has
    // one, else white on black; SGR only when the colours change.
    let colors = profile::for_rom(&game.name).colors;
    if wide {
        // 1:1 half-block cells: fg = the cell's top pixel, bg = the bottom.
        for i in 0..half_rows {
            s.push_str(&format!("\x1b[{};{}H", y0 + i + 1, x0 + 1));
            let mut prev_fg = [0u8; 3];
            let mut prev_bg = [0u8; 3];
            let mut first = true;
            for x in 0..w {
                let (p1t, p1b) = (display.get(x, i * 2), display.get(x, i * 2 + 1));
                let (p2t, p2b) = (
                    display.get_plane(1, x, i * 2),
                    display.get_plane(1, x, i * 2 + 1),
                );
                let top = p1t || p2t;
                let bottom = p1b || p2b;
                let fg = pixel_color(p1t, p2t, colors);
                let bg = pixel_color(p1b, p2b, colors);
                if first || fg != prev_fg || bg != prev_bg {
                    s.push_str(&format!(
                        "\x1b[38;2;{};{};{}m\x1b[48;2;{};{};{}m",
                        fg[0], fg[1], fg[2], bg[0], bg[1], bg[2]
                    ));
                    prev_fg = fg;
                    prev_bg = bg;
                    first = false;
                }
                s.push(match (top, bottom) {
                    (true, true) => '\u{2588}',  // █
                    (true, false) => '\u{2580}', // ▀
                    (false, true) => '\u{2584}', // ▄
                    (false, false) => ' ',
                });
            }
            s.push_str("\x1b[0m\x1b[K");
        }
    } else {
        // Narrow hires: 2x2 pixels per cell as quadrant glyphs. A glyph
        // carries one foreground colour, so the first lit quadrant's colour
        // wins (a mixed cell loses the other plane's colour — the best a
        // two-colour glyph can do); unlit quadrants keep the background.
        let bg = pixel_color(false, false, colors);
        for cy in 0..half_rows {
            s.push_str(&format!("\x1b[{};{}H", y0 + cy + 1, x0 + 1));
            let mut prev_fg = bg;
            let mut first = true;
            for cx in 0..w / 2 {
                let px = |dx: usize, dy: usize| {
                    let (x, y) = (cx * 2 + dx, cy * 2 + dy);
                    let (p1, p2) = (display.get(x, y), display.get_plane(1, x, y));
                    (p1 || p2, pixel_color(p1, p2, colors))
                };
                let (tl, tl_c) = px(0, 0);
                let (tr, tr_c) = px(1, 0);
                let (bl, bl_c) = px(0, 1);
                let (br, br_c) = px(1, 1);
                let mask =
                    (tl as usize) << 3 | (tr as usize) << 2 | (bl as usize) << 1 | br as usize;
                let fg = if tl {
                    tl_c
                } else if tr {
                    tr_c
                } else if bl {
                    bl_c
                } else if br {
                    br_c
                } else {
                    bg
                };
                if first || fg != prev_fg {
                    s.push_str(&format!(
                        "\x1b[38;2;{};{};{}m\x1b[48;2;{};{};{}m",
                        fg[0], fg[1], fg[2], bg[0], bg[1], bg[2]
                    ));
                    prev_fg = fg;
                    first = false;
                }
                s.push(quadrant_glyph(mask));
            }
            s.push_str("\x1b[0m\x1b[K");
        }
    }
    let prof = profile::for_rom(&game.name);
    let mut status = format!("{}  |  {}  |  P pause  Esc back/quit", game.name, prof.keys);
    // Score on the status line (PLAN item 12 gave Super Square its
    // crash-screen score; the Br8kout fix item gave Br8kout a play-phase
    // score — GOAL M7 promises "score changes" and the ROM keeps no score
    // byte, so the number is derived from the brick field's own pixels).
    match prof.score {
        Some(profile::ScoreSource::RomByte(addr)) => status.push_str(&format!(
            "  |  score: {}",
            game.machine.mem.data[addr as usize]
        )),
        Some(profile::ScoreSource::BricksErased) => {
            // Br8kout's brick field (drawWalls @0x211): 7 rows y=2,4,..,14
            // x 7 six-pixel dashes x=5,13,..,53. The ball's XOR toggles
            // these pixels; the score counts how many are currently erased.
            let mut erased = 0usize;
            for yi in 0..7 {
                for xi in 0..7 {
                    for dx in 0..6 {
                        if !display.get(5 + 8 * xi + dx, 2 + 2 * yi) {
                            erased += 1;
                        }
                    }
                }
            }
            status.push_str(&format!("  |  score: {erased}"));
        }
        None => {}
    }
    if game.machine.cpu.st > 0 {
        status.push_str("  |  ♪ beep");
    }
    if game.paused {
        status.push_str("  |  paused");
    }
    s.push_str(&format!("\x1b[{rows};1H{status}\x1b[K"));
}
