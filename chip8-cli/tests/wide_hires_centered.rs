//! re-verify (t1-speed red on the current tree): the hires-width render rework
//! centred the 1:1 wide-pane picture (`cols >= w`) by `need_cols = w/2` instead
//! of the drawn width `w`, so at 150 columns the picture started at x0 =
//! (150-64)/2 = 43 and its right 21 columns ran off the pane — checks/t1.sh
//! decodes at the centred x0 = (150-128)/2 = 11 and matched nothing ("best
//! diffs 5346/5346 > 4"). Expected picture: GOAL's documented Super Square
//! rate frames (t1_rate.rs `goal_reference_ppms` recipe — programs.json
//! tickrate 500, GOAL line 39 once-per-frame timer tick, shift VY, W@10 with a
//! 5-frame hold), built in-process from the outside, NOT the profile's output.
//! Red before the centring fix (picture off-centre and clipped at 150 cols),
//! green after. Driven through a real tmux pane at t1.sh's exact size.

use chip8_core::{Machine, Settings};
use std::collections::HashMap;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_chip8-cli");

fn sleep(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn rom_path() -> String {
    format!("{}/../roms/supersquare.ch8", env!("CARGO_MANIFEST_DIR"))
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
            .args(["send-keys", "-t", &self.name])
            .args(keys)
            .status()
            .expect("send-keys");
        assert!(st.success(), "send-keys failed");
    }
    fn capture(&self) -> String {
        let out = Command::new("tmux")
            .args(["capture-pane", "-p", "-t", &self.name])
            .output()
            .expect("capture-pane");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        let _ = Command::new("tmux")
            .args(["kill-session", "-t", &self.name])
            .status();
    }
}

/// GOAL's documented Super Square rate, built from the outside (same recipe as
/// t1_rate.rs `goal_machine`): tickrate 500, hardware once-per-frame timer
/// tick, shift VY. Emits the 128x64 screen at every frame 20..=240 with the
/// W-start script (W@10, released f15) — the reference set the TUI capture is
/// best-matched against, exactly as checks/t1.sh does.
fn goal_references() -> HashMap<u32, Vec<u8>> {
    let rom = std::fs::read(rom_path()).expect("roms/supersquare.ch8 readable");
    let mut m = Machine::new(
        &rom,
        Settings {
            shift_vy: true,
            ..Settings::default()
        },
    )
    .expect("rom loads");
    m.set_tickrate(500);
    let mut refs = HashMap::new();
    let mut keys = [false; 16];
    for f in 0..=240u32 {
        if f == 10 {
            keys[5] = true;
        }
        if f == 15 {
            keys[5] = false;
        }
        m.frame(&keys).expect("no halt");
        if (20..=240).contains(&f) && f % 5 == 0 {
            let d = m.display();
            let (w, h) = (d.width(), d.height());
            refs.insert(f, (0..w * h).map(|i| d.get(i % w, i / w) as u8).collect());
        }
    }
    refs
}

/// Decode the wide-pane 1:1 half-block picture at the centred position
/// (checks/t1.sh's decoder verbatim: X0 = (150-128)/2 = 11, Y0 = (44-32)/2 = 6).
fn decode(cap: &str) -> Vec<u8> {
    let glyph = |c: char| match c {
        '\u{2588}' => (1u8, 1u8),
        '\u{2580}' => (1, 0),
        '\u{2584}' => (0, 1),
        _ => (0, 0),
    };
    let rows: Vec<&str> = cap.split('\n').collect();
    let mut bits = Vec::with_capacity(64 * 128);
    for r in 0..32 {
        let line = rows[6 + r];
        let mut tops = Vec::new();
        let mut bots = Vec::new();
        for c in 0..128 {
            let ch = line.chars().nth(11 + c).unwrap_or(' ');
            let (t, b) = glyph(ch);
            tops.push(t);
            bots.push(b);
        }
        bits.extend(tops);
        bits.extend(bots);
    }
    bits
}

#[test]
fn wide_pane_picture_is_centred_and_matches_goal_rate() {
    let refs = goal_references();
    let p = Pane::new("wide150", 150, 45, &format!("{BIN} {}", rom_path()));
    sleep(1500);
    p.send(&["-l", "W"]);
    sleep(1500);
    let cap = p.capture();
    let bits = decode(&cap);
    let (best, f) = refs
        .iter()
        .map(|(f, r)| (r.iter().zip(&bits).filter(|(a, b)| a != b).count(), *f))
        .min()
        .expect("refs non-empty");
    assert!(
        best <= 4,
        "the 150-col wide-pane picture does not match any GOAL-rate frame \
         (best diffs {best}/8192 > 4 at ref frame {f}) — the wide path draws \
         it off-centre (x0 != (cols-w)/2 = 11) or clipped, the t1-speed red"
    );
}
