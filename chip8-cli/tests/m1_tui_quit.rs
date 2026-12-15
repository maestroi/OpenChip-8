//! M1 TUI quit-input tests: the loop's check pipes `printf '\x1b'` through
//! `sh -c` (dash), where printf emits the LITERAL text `\x1b`, not an ESC byte.
//! The TUI must treat that literal sequence as a quit request, alongside the
//! real ESC byte and q/Q.

use chip8_cli::tui::QuitScanner;

fn quit(feed: &[&[u8]]) -> bool {
    let mut s = QuitScanner::new();
    let mut out = false;
    for chunk in feed {
        out |= s.feed(chunk);
    }
    out
}

#[test]
fn real_esc_quits() {
    assert!(quit(&[&[0x1b]]));
}

#[test]
fn q_and_capital_q_quit() {
    assert!(quit(&[b"q"]));
    assert!(quit(&[b"Q"]));
}

#[test]
fn literal_backslash_x1b_text_quits() {
    // dash `printf '\x1b'` sends: 5c 78 31 62
    assert!(quit(&[b"\\x1b"]));
}

#[test]
fn literal_sequence_split_across_reads_still_quits() {
    assert!(!quit(&[b"\\x1"]));
    assert!(quit(&[b"\\x1", b"b"]));
}

#[test]
fn game_keys_alone_do_not_quit() {
    assert!(!quit(&[b"x"])); // keypad key 13
    assert!(!quit(&[b"1"])); // keypad key 0
    assert!(!quit(&[b"a"]));
    assert!(!quit(&[b""]));
    assert!(!quit(&[b"abc"]));
}

#[test]
fn partial_sequences_do_not_accumulate_forever() {
    // Two partial prefixes then the final byte: tail must still complete the
    // sequence, but old partials must be dropped (bounded memory).
    assert!(quit(&[b"\\x1", b"\\x1", b"b"]));
    assert!(!quit(&[b"\\x1", b"\\x1", b"\\x1"]));
}
