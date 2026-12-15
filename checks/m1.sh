#!/bin/sh
# checks/m1.sh — milestone M1 acceptance check, end to end.
# Convention for m1.sh–m12.sh: checks/README.md. POSIX sh only — the loop runs
# checks via `sh -c` and /bin/sh is dash here: no bashisms, ESC is printf
# '\033' (octal), not '\x1b'. Exits 0 exactly while M1 is met; on failure
# prints one "M1 not met: <reason>" line on stderr and exits 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/br8kout.ch8"
MISSING="$root/roms/nope.ch8"
SESSION=m1-check
PPM=$(mktemp "${TMPDIR:-/tmp}/checks-m1-XXXXXX") || exit 1

cleanup() {
    tmux kill-session -t "$SESSION" 2>/dev/null || true
    rm -f "$PPM"
}
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m1.sh: M1 not met: $*" >&2
    exit 1
}

command -v cargo  >/dev/null 2>&1 || fail "cargo not installed"
command -v script >/dev/null 2>&1 || fail "script(1) not installed"
command -v tmux   >/dev/null 2>&1 || fail "tmux not installed"
[ -f "$ROM" ] || fail "$ROM is missing"

# 1. the workspace builds.
cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# 2. --help prints the keypad map (COSMAC VIP, hex 1..F).
"$BIN" --help 2>/dev/null | grep -q "Z X C V" || fail "--help does not print the keypad map (no 'Z X C V')"

# 3. a missing ROM is exactly one error line with exit 1.
err=$("$BIN" "$MISSING" 2>&1)
rc=$?
[ "$rc" -eq 1 ] || fail "missing ROM exits $rc, want 1 (output: $err)"
lines=$(printf '%s\n' "$err" | wc -l | tr -d ' ')
[ "$lines" -eq 1 ] || fail "missing ROM prints $lines line(s), want 1 (output: $err)"

# 4. --headless --frames 1 writes a 64x32 P6 PPM (header + full pixel data).
"$BIN" --headless --frames 1 --screenshot "$PPM" "$ROM" >/dev/null 2>&1 || fail "headless run failed"
[ -s "$PPM" ] || fail "screenshot not written"
magic=$(head -c 2 "$PPM")
dims=$(head -c 20 "$PPM" | sed -n '2p')
maxv=$(head -c 20 "$PPM" | sed -n '3p')
size=$(wc -c < "$PPM" | tr -d ' ')
[ "$magic" = "P6" ]  || fail "screenshot magic '$magic', want P6"
[ "$dims" = "64 32" ] || fail "screenshot dimensions '$dims', want 64 32"
[ "$maxv" = "255" ]   || fail "screenshot maxval '$maxv', want 255"
# 13-byte header ("P6\n64 32\n255\n") + 64*32*3 pixel bytes.
[ "$size" -ge 6157 ] || fail "screenshot is $size bytes, want >= 6157 (header + 64*32*3 pixels)"

# 5. Esc returns to the ROM list and q quits the TUI (GOAL: "Esc returns to
# the list; Esc in the list (or q) quits" — the pre-M11 "Esc quits the TUI"
# premise is refuted; m1-conflict ruling). Measured in a real 80x24 tmux
# pane: script without a tty gives a 0x0 pty here, so tmux carries these
# legs (CHECKS.md).
tmux kill-session -t "$SESSION" 2>/dev/null || true
tmux new-session -d -s "$SESSION" -x 80 -y 24 "$BIN $ROM; echo APP-EXITED; sleep 30" || fail "tmux new-session failed"
sleep 1.5
tmux send-keys -t "$SESSION" Escape || fail "tmux send-keys Escape failed"
sleep 1.5
cap=$(tmux capture-pane -p -t "$SESSION" 2>/dev/null) || fail "tmux capture-pane failed"
case "$cap" in
    *APP-EXITED*) fail "Esc quit the TUI instead of returning to the ROM list" ;;
    *Br8kout*) ;;
    *) fail "Esc did not return to the ROM list (no list entry in pane)" ;;
esac
tmux send-keys -t "$SESSION" q || fail "tmux send-keys q failed"
sleep 1.5
cap=$(tmux capture-pane -p -t "$SESSION" 2>/dev/null) || fail "tmux capture-pane failed"
case "$cap" in
    *APP-EXITED*) ;;
    *) fail "q did not quit the TUI (no APP-EXITED marker in pane)" ;;
esac

# 6. ...and leaves the terminal clean: after quitting the app is gone (the
# wrapper's APP-EXITED marker printed) and echo is back on (typed text
# appears in the capture; a raw terminal would swallow it).
tmux send-keys -t "$SESSION" 'echo TERM-CLEAN' Enter || fail "tmux send-keys echo failed"
sleep 1
cap=$(tmux capture-pane -p -t "$SESSION" 2>/dev/null) || fail "tmux capture-pane failed"
case "$cap" in
    *TERM-CLEAN*) ;;
    *) fail "terminal not left clean after quit (echo not restored: no TERM-CLEAN in pane)" ;;
esac

exit 0
