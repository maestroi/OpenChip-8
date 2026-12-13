#!/bin/sh
# checks/m11.sh — milestone M11 acceptance check: TUI complete.
#   no arguments opens the full-screen ROM list (titles + platform), arrows +
#   Enter start a game drawn in half-blocks with a status line carrying the
#   game's keys and "P pause  Esc back/quit"; a too-small terminal says which
#   size is needed; a mid-run resolution switch redraws at the new size; Esc
#   returns to the list and q restores the terminal exactly (echo back on).
# Convention: checks/README.md (tmux with explicit size). POSIX sh only (dash).
# Exits 0 exactly while M11 is met; on failure prints one "M11 not met: <reason>"
# line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
S1=m11-list
S2=m11-small
S3=m11-resize

cleanup() {
    tmux kill-session -t "$S1" 2>/dev/null || true
    tmux kill-session -t "$S2" 2>/dev/null || true
    tmux kill-session -t "$S3" 2>/dev/null || true
}
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m11.sh: M11 not met: $*" >&2
    exit 1
}

command -v cargo >/dev/null 2>&1 || fail "cargo not installed"
command -v tmux  >/dev/null 2>&1 || fail "tmux not installed"
[ -f "$root/roms/br8kout.ch8" ]     || fail "roms/br8kout.ch8 is missing"
[ -f "$root/roms/supersquare.ch8" ] || fail "roms/supersquare.ch8 is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# 1. no arguments opens the ROM list: titles, platform, one-line how-to.
tmux kill-session -t "$S1" 2>/dev/null || true
tmux new-session -d -s "$S1" -x 100 -y 40 "$BIN; echo APP-EXITED; sleep 120" ||
    fail "tmux new-session (list) failed"
sleep 1.5
cap=$(tmux capture-pane -p -t "$S1" 2>/dev/null) || fail "capture list"
case "$cap" in
    *Br8kout*Danm8ku*Binding*) ;;
    *) fail "no-args screen is not the ROM list (titles missing)" ;;
esac
printf '%s' "$cap" | grep -Eiq 'chip-?8|super' || fail "ROM list shows no platform"
printf '%s' "$cap" | grep -Eiq 'keys|play'    || fail "ROM list shows no one-line how-to"

# 2. arrows + Enter start a game: half-block picture + status line.
tmux send-keys -t "$S1" Down || fail "send-keys Down"
sleep 0.3
tmux send-keys -t "$S1" Enter || fail "send-keys Enter"
sleep 1.5
cap=$(tmux capture-pane -p -t "$S1" 2>/dev/null) || fail "capture game"
printf '%s' "$cap" | grep -q '[▀▄█]' || fail "started game shows no half-block picture"
status=$(printf '%s\n' "$cap" | tail -n 1)
printf '%s' "$status" | grep -Eq 'P pause[[:space:]]+Esc back/quit' ||
    fail "status line lacks 'P pause  Esc back/quit' (got: $status)"
printf '%s' "$status" | grep -q 'A' && printf '%s' "$status" | grep -q 'D' ||
    fail "status line lacks the game's keys (got: $status)"

# 3. a too-small terminal says which size is needed.
tmux kill-session -t "$S2" 2>/dev/null || true
tmux new-session -d -s "$S2" -x 20 -y 8 "$BIN $root/roms/br8kout.ch8; sleep 30" ||
    fail "tmux new-session (small) failed"
sleep 1.5
cap=$(tmux capture-pane -p -t "$S2" 2>/dev/null) || fail "capture small"
printf '%s' "$cap" | grep -Eiq '64x16|too small' ||
    fail "20x8 terminal does not say which size is needed"
tmux kill-session -t "$S2" 2>/dev/null || true

# 4. mid-run resolution switch redraws at the new size (hires in a small pane,
#    then the pane grows).
tmux kill-session -t "$S3" 2>/dev/null || true
tmux new-session -d -s "$S3" -x 60 -y 20 "$BIN $root/roms/supersquare.ch8; sleep 60" ||
    fail "tmux new-session (resize) failed"
sleep 1.5
before=$(tmux capture-pane -p -t "$S3" 2>/dev/null) || fail "capture resize before"
tmux resize-window -t "$S3" -x 140 -y 40 || fail "resize-window"
sleep 1.5
after=$(tmux capture-pane -p -t "$S3" 2>/dev/null) || fail "capture resize after"
[ "$before" != "$after" ] || fail "resolution switch did not redraw at the new size"
printf '%s' "$after" | grep -q '[▀▄█]' || fail "after the resize no picture is drawn"
tmux kill-session -t "$S3" 2>/dev/null || true

# 5. Esc returns to the list; q restores the terminal exactly.
tmux send-keys -t "$S1" Escape || fail "send-keys Escape"
sleep 1.5
cap=$(tmux capture-pane -p -t "$S1" 2>/dev/null) || fail "capture after Esc"
case "$cap" in
    *APP-EXITED*) fail "Esc quit instead of returning to the list" ;;
    *Br8kout*) ;;
    *) fail "Esc did not return to the ROM list" ;;
esac
tmux send-keys -t "$S1" q || fail "send-keys q"
sleep 1
tmux send-keys -t "$S1" 'echo TERM-CLEAN' Enter || fail "send-keys echo"
sleep 1
cap=$(tmux capture-pane -p -t "$S1" 2>/dev/null) || fail "capture after q"
case "$cap" in
    *APP-EXITED*) ;;
    *) fail "q did not end the session" ;;
esac
case "$cap" in
    *TERM-CLEAN*) ;;
    *) fail "terminal not restored exactly after q (echo not back on)" ;;
esac

exit 0