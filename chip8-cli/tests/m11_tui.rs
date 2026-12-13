//! M11 TUI tests: no-args opens the full-screen ROM list (titles, platform,
//! how-to), Down+Enter start a game drawn in half-blocks with a status line
//! carrying the game's keys and "P pause  Esc back/quit", a too-small terminal
//! says which size is needed, a mid-run resize redraws centred at the new
//! size, Esc returns to the list and q restores the terminal exactly.
//! Red before M11: no-args exits with "error: no ROM given" (no list), the
//! game view has no status line, no size checks and no resize redraw.
//! Driven through real tmux panes at explicit sizes (checks/README.md rule).

use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_chip8-cli");

fn sleep(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn rom(name: &str) -> String {
    format!("{}/../roms/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn has_block(s: &str) -> bool {
    s.contains('\u{2580}') || s.contains('\u{2584}') || s.contains('\u{2588}')
}

struct Pane {
    name: String,
}

impl Pane {
    fn new(tag: &str, x: u32, y: u32, cmd: &str) -> Pane {
        static N: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "q8-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        );
        let st = Command::new("tmux")
            .args([
                "new-session",
                "-d",
                "-s",
                &name,
                "-x",
                &x.to_string(),
                "-y",
                &y.to_string(),
                cmd,
            ])
            .status()
            .expect("tmux available");
        assert!(st.success(), "tmux new-session {name} failed");
        sleep(200);
        Pane { name }
    }
    fn send(&self, keys: &[&str]) {
        let st = Command::new("tmux")
            .arg("send-keys")
            .arg("-t")
            .arg(&self.name)
            .args(keys)
            .status()
            .expect("send-keys");
        assert!(st.success(), "send-keys {keys:?} failed");
    }
    fn capture(&self) -> String {
        let out = Command::new("tmux")
            .args(["capture-pane", "-p", "-t", &self.name])
            .output()
            .expect("capture-pane");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }
    fn resize(&self, x: u32, y: u32) {
        let st = Command::new("tmux")
            .args([
                "resize-window",
                "-t",
                &self.name,
                "-x",
                &x.to_string(),
                "-y",
                &y.to_string(),
            ])
            .status()
            .expect("resize-window");
        assert!(st.success(), "resize-window failed");
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        let _ = Command::new("tmux")
            .args(["kill-session", "-t", &self.name])
            .status();
    }
}

#[test]
fn no_args_opens_list_and_arrows_enter_play_esc_returns_q_quits() {
    let p = Pane::new(
        "list",
        100,
        40,
        &format!("{BIN}; echo APP-EXITED; sleep 60"),
    );
    sleep(1300);
    let cap = p.capture();

    // 1. the list: titles in plan order, a platform, a one-line how-to.
    let (b, d, i) = (
        cap.find("Br8kout")
            .unwrap_or_else(|| panic!("no Br8kout in no-args screen:\n{cap}")),
        cap.find("Danm8ku")
            .unwrap_or_else(|| panic!("no Danm8ku:\n{cap}")),
        cap.find("Binding")
            .unwrap_or_else(|| panic!("no Binding:\n{cap}")),
    );
    assert!(b < d && d < i, "titles out of order:\n{cap}");
    let lower = cap.to_lowercase();
    assert!(
        lower.contains("chip-8") || lower.contains("chip8") || lower.contains("super"),
        "list shows no platform:\n{cap}"
    );
    assert!(
        lower.contains("keys") || lower.contains("play"),
        "list shows no one-line how-to:\n{cap}"
    );

    // 2. Down + Enter start a game: half-block picture + status line.
    p.send(&["Down"]);
    sleep(300);
    p.send(&["Enter"]);
    sleep(1500);
    let cap = p.capture();
    assert!(
        has_block(&cap),
        "started game shows no half-block picture:\n{cap}"
    );
    let status = cap.lines().last().unwrap_or("").to_string();
    assert!(
        status.contains("P pause  Esc back/quit"),
        "status lacks 'P pause  Esc back/quit': {status}"
    );
    assert!(
        status.contains('A') && status.contains('D'),
        "status lacks the game's keys: {status}"
    );

    // 3. Esc returns to the list (it does not quit).
    p.send(&["Escape"]);
    sleep(1500);
    let cap = p.capture();
    assert!(
        !cap.contains("APP-EXITED"),
        "Esc quit instead of returning to the list"
    );
    assert!(
        cap.contains("Br8kout"),
        "Esc did not return to the ROM list:\n{cap}"
    );

    // 4. q quits and restores the terminal exactly (echo back on).
    p.send(&["q"]);
    sleep(800);
    p.send(&["echo", "TERM-CLEAN", "Enter"]);
    sleep(800);
    let cap = p.capture();
    assert!(
        cap.contains("APP-EXITED"),
        "q did not end the session:\n{cap}"
    );
    assert!(
        cap.contains("TERM-CLEAN"),
        "terminal not restored (echo not back on):\n{cap}"
    );
}

#[test]
fn too_small_terminal_says_which_size_is_needed() {
    let p = Pane::new(
        "small",
        20,
        8,
        &format!("{BIN} {}; sleep 30", rom("br8kout.ch8")),
    );
    sleep(1300);
    let cap = p.capture();
    let lower = cap.to_lowercase();
    assert!(
        lower.contains("too small") || lower.contains("64x16"),
        "20x8 terminal does not say which size is needed:\n{cap}"
    );
}

#[test]
fn mid_run_resize_redraws_at_the_new_size() {
    let p = Pane::new(
        "resize",
        60,
        20,
        &format!("{BIN} {}; sleep 60", rom("supersquare.ch8")),
    );
    sleep(1300);
    let before = p.capture();
    assert!(
        before.to_lowercase().contains("too small"),
        "60x20 pane (64-col picture needs 64) should report too small:\n{before}"
    );
    p.resize(140, 40);
    sleep(1500);
    let after = p.capture();
    assert!(
        before != after,
        "resolution switch did not redraw at the new size"
    );
    assert!(
        has_block(&after),
        "after the resize no picture is drawn:\n{after}"
    );
    let centred = after.lines().filter(|l| has_block(l)).any(|l| {
        let lead = l.len() - l.trim_start().len();
        lead >= 5
    });
    assert!(centred, "picture is not centred at 140x40:\n{after}");
}
