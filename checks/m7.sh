#!/bin/sh
# checks/m7.sh — milestone M7 acceptance check: Br8kout plays in the TUI.
#   paddle slides with A/D over short no-wrap holds (measured: the paddle
#   row's first block column moves right over 5 D sends, left over 5 A
#   sends — br8kout wraps the paddle on long holds, so the old 1.65 s
#   D-hold "first col rises" premise is unsatisfiable under spec-correct
#   behaviour; m7-paddle-superseded ruling), bricks disappear / the score
#   changes (measured: the top picture region's lit-cell count drops over
#   20s of unattended play — a correct 7-instructions-per-frame Br8kout
#   reaches the bricks well inside that; a slideshow fails the liveness
#   leg, a too-slow one fails the brick leg), Esc returns to the ROM list
#   and q leaves the terminal exactly as it was (echo back on).
# Convention: checks/README.md (tmux with explicit size; ESC via send-keys).
# POSIX sh only (dash). Exits 0 exactly while M7 is met; on failure prints one
# "M7 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/br8kout.ch8"
SESSION=m7-play
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-m7-XXXXXX") || exit 1

cleanup() {
    tmux kill-session -t "$SESSION" 2>/dev/null || true
    rm -rf "$DIR"
}
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m7.sh: M7 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v tmux    >/dev/null 2>&1 || fail "tmux not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

tmux kill-session -t "$SESSION" 2>/dev/null || true
tmux new-session -d -s "$SESSION" -x 100 -y 40 "$BIN $ROM; echo APP-EXITED; sleep 60" ||
    fail "tmux new-session failed"
sleep 2
tmux capture-pane -p -t "$SESSION" > "$DIR/c0.txt" 2>/dev/null || fail "capture c0"

# paddle: short no-wrap holds — 5 D sends, then 5 A sends (the terminal
# repeats presses; the product holds a key while presses keep arriving; a
# long hold wraps the paddle past col 63 per GOAL's br8kout options, so the
# holds stay short — m7-paddle-superseded ruling).
hold() {
    i=1
    while [ $i -le 5 ]; do
        tmux send-keys -t "$SESSION" "$1" || fail "send-keys $1"
        sleep 0.07
        i=$((i + 1))
    done
}
hold d
sleep 0.6
tmux capture-pane -p -t "$SESSION" > "$DIR/c1.txt" 2>/dev/null || fail "capture c1"
hold a
sleep 0.6
tmux capture-pane -p -t "$SESSION" > "$DIR/c2.txt" 2>/dev/null || fail "capture c2"

paddle_start() {
    python3 - "$1" <<'EOF'
import sys
rows = [l for l in open(sys.argv[1], encoding='utf-8', errors='replace').read().splitlines()
        if any(c in "▀▄█" for c in l)]
if not rows:
    print(-1)
else:
    print(next(i for i, c in enumerate(rows[-1]) if c in "▀▄█"))
EOF
}
top_count() {
    python3 - "$1" <<'EOF'
import sys
rows = [l for l in open(sys.argv[1], encoding='utf-8', errors='replace').read().splitlines()
        if any(c in "▀▄█" for c in l)]
print(sum(l.count(c) for c in "▀▄█" for l in rows[:8]))
EOF
}

s0=$(paddle_start "$DIR/c0.txt")
s1=$(paddle_start "$DIR/c1.txt")
s2=$(paddle_start "$DIR/c2.txt")
[ "$s1" -gt "$s0" ] || fail "paddle did not slide right with D (start col $s0 -> $s1)"
[ "$s2" -lt "$s1" ] || fail "paddle did not slide left with A (start col $s1 -> $s2)"

# unattended play: bricks disappear / score changes, and the game is alive.
# The top-region count is sampled through the window (c2 plus every 2 s to
# 20 s), not only at its end: the ROM restarts silently on a ball loss
# (ball-loss evidence — the screen clears and the field resets), so an
# end-point-only sample reads a post-loss reset as "no brick broke" even
# when bricks broke mid-window (measured 2026-12-14: 295 -> 109 at c2 ->
# 295 after loss+reset at the 20 s endpoint; QA's verbatim run caught
# 295 -> 133 with no loss by the endpoint). Any sample below the start
# count proves bricks broke / the score changed; the last sample still
# carries the frozen-screen (slideshow) guard.
t0=$(top_count "$DIR/c0.txt")
tmin=$(top_count "$DIR/c2.txt")
sleep 2
tmux capture-pane -p -t "$SESSION" > "$DIR/c3.txt" 2>/dev/null || fail "capture c3"
i=1
while [ $i -le 9 ]; do
    t=$(top_count "$DIR/c3.txt")
    [ "$t" -lt "$tmin" ] && tmin=$t
    sleep 2
    tmux capture-pane -p -t "$SESSION" > "$DIR/c3.txt" 2>/dev/null || fail "capture c3"
    i=$((i + 1))
done
t=$(top_count "$DIR/c3.txt")
[ "$t" -lt "$tmin" ] && tmin=$t
cmp -s "$DIR/c2.txt" "$DIR/c3.txt" && fail "screen frozen after 20s of play (slideshow)"
[ "$tmin" -lt "$t0" ] || fail "no brick broke / score never changed in 20s (top-region lit cells $t0 -> min $tmin)"

# Esc returns to the list; q quits leaving the terminal clean.
tmux send-keys -t "$SESSION" Escape || fail "send-keys Escape"
sleep 1.5
cap=$(tmux capture-pane -p -t "$SESSION" 2>/dev/null) || fail "capture after Esc"
case "$cap" in
    *APP-EXITED*) fail "Esc quit the game instead of returning to the ROM list" ;;
    *Br8kout*) ;;
    *) fail "Esc did not return to the ROM list" ;;
esac
tmux send-keys -t "$SESSION" q || fail "send-keys q"
sleep 1
tmux send-keys -t "$SESSION" 'echo TERM-CLEAN' Enter || fail "send-keys echo"
sleep 1
cap=$(tmux capture-pane -p -t "$SESSION" 2>/dev/null) || fail "capture after q"
case "$cap" in
    *APP-EXITED*) ;;
    *) fail "q did not end the session" ;;
esac
case "$cap" in
    *TERM-CLEAN*) ;;
    *) fail "terminal not left clean after q (echo not restored)" ;;
esac

exit 0