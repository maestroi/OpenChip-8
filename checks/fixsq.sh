#!/bin/sh
# checks/fixsq.sh — the one Super Square play-phase gate (recalibrated per the
# DIRECTION/CHECKS fixsq rulings: the old f1 probe `█ █    █` is the
# column-invariant col-59 death-freeze artifact pinned by
# chip8-core/tests/supersquare_realtime.rs, and the TUI real-time path is
# measured faithful — tmux capture 4 s after W == headless frame 240, 0
# mismatches/32x128 — so this gates the ruled play-phase semantics only, no
# product change). Release build, tmux 150x45 (hires needs >=128 cols):
#   leg 1: 4 s after W the capture shows the clean `█    █` square outline
#          (supersquare.8o drawSetup draws the 8-row sprite
#          00/7E/42/42/42/42/7E/00 at (60,28): the static outline x61-66
#          renders as `█    █` in half-blocks — exact ROM constants, not our
#          output) and one D press later (~1 s) the capture still shows
#          `█    █` and differs from the 4-s capture (steering acted within
#          ~1 s; exact motion stays pinned by CHECKS.md fixsq-steer-dot).
#   leg 2: the screen keeps changing 12 s after W (the f2 liveness leg,
#          verbatim from the retired check).
# Exits 0 exactly while both legs pass; on failure prints one
# "checks/fixsq.sh: fixsq not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/release/chip8-cli"
ROM="$root/roms/supersquare.ch8"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-fixsq-XXXXXX") || exit 1

cleanup() {
    tmux kill-session -t fixsq1 2>/dev/null || true
    tmux kill-session -t fixsq2 2>/dev/null || true
    rm -rf "$DIR"
}
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/fixsq.sh: fixsq not met: $*" >&2
    exit 1
}

command -v tmux  >/dev/null 2>&1 || fail "tmux not installed"
command -v cargo >/dev/null 2>&1 || fail "cargo not installed"
[ -f "$ROM" ] || fail "$ROM is missing"
cargo build --release -p chip8-cli >/dev/null 2>&1 ||
    fail "cargo build --release -p chip8-cli failed"
[ -x "$BIN" ] || fail "$BIN is missing"

# Open Super Square from the no-args list (Down Down Enter) and start it with W.
# The binary is the session command (no shell prompt), so there is NO first
# Enter — one would pick list item 0 (Br8kout) before the Down Down walk;
# the retired check's first Enter was eaten by the shell prompt.
start_game() {
    tmux kill-session -t "$1" 2>/dev/null || true
    tmux new-session -d -s "$1" -x 150 -y 45 "$BIN" || fail "tmux session $1 failed to start"
    sleep 1.5
    tmux send-keys -t "$1" Down;  sleep 0.3
    tmux send-keys -t "$1" Down;  sleep 0.3
    tmux send-keys -t "$1" Enter; sleep 1.5
    tmux send-keys -t "$1" -l W
}

# leg 1: clean `█    █` outline at 4 s; after one D press still there + changed.
start_game fixsq1
sleep 4
tmux capture-pane -p -t fixsq1 > "$DIR/c1" || fail "capture 4 s after W failed"
grep -q '█    █' "$DIR/c1" ||
    fail "no clean '█    █' square outline 4 s after W (play phase not on screen)"
tmux send-keys -t fixsq1 -l D
sleep 1
tmux capture-pane -p -t fixsq1 > "$DIR/c2" || fail "capture after the D press failed"
grep -q '█    █' "$DIR/c2" ||
    fail "the '█    █' outline is gone one D press after W"
cmp -s "$DIR/c1" "$DIR/c2" &&
    fail "one D press did not change the screen (steering not acting within ~1 s)"
tmux kill-session -t fixsq1 2>/dev/null || true

# leg 2: liveness — the screen keeps changing 12 s after W (verbatim f2).
start_game fixsq2
sleep 12
tmux capture-pane -p -t fixsq2 > "$DIR/a" || fail "capture at 12 s after W failed"
sleep 2
tmux capture-pane -p -t fixsq2 > "$DIR/b" || fail "capture 2 s later failed"
cmp -s "$DIR/a" "$DIR/b" &&
    fail "the screen is static 12 s after W (game not alive)"
tmux kill-session -t fixsq2 2>/dev/null || true

exit 0