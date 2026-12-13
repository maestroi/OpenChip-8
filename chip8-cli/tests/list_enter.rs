//! Fix: the ROM list must start the selected game on the Enter key.
//! Measured 2026-12-13 (tmux 3.4, `cat -v` on the pty): `send-keys Return`
//! does NOT send a CR byte — `Return` is not a tmux key name, so tmux sends
//! the LITERAL text "Return" (bytes 52 65 74 75 72 6e), while `send-keys
//! Enter` sends CR (0x0d). The parser already maps real CR/LF bytes to
//! Nav::Enter; the literal text "Return" must be Enter too — the same
//! convention as QuitScanner accepting literal `\x1b` text (m1_tui_quit.rs).

use chip8_cli::tui::{KeyParser, Nav};

fn navs(chunks: &[&[u8]]) -> Vec<Nav> {
    let mut p = KeyParser::new();
    let mut out = Vec::new();
    let now = std::time::Instant::now();
    for c in chunks {
        out.extend(p.feed(c, now));
    }
    out
}

#[test]
fn literal_return_text_is_enter() {
    assert_eq!(navs(&[b"Return"]), vec![Nav::Enter]);
}

#[test]
fn literal_return_split_across_reads_is_enter() {
    assert_eq!(navs(&[b"Retur", b"n"]), vec![Nav::Enter]);
}

#[test]
fn real_cr_and_lf_bytes_are_enter() {
    assert_eq!(navs(&[b"\r"]), vec![Nav::Enter]);
    assert_eq!(navs(&[b"\n"]), vec![Nav::Enter]);
}

#[test]
fn game_keys_survive_alongside_literal_text() {
    assert_eq!(navs(&[b"e"]), vec![Nav::Key(6)]);
    assert_eq!(navs(&[b"Return", b"e"]), vec![Nav::Enter, Nav::Key(6)]);
}

#[test]
fn near_literal_text_is_not_enter() {
    assert!(!navs(&[b"Reutrn"]).contains(&Nav::Enter));
}

#[test]
fn quit_key_still_quits() {
    assert_eq!(navs(&[b"q"]), vec![Nav::Quit]);
}
