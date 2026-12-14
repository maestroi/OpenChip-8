#!/bin/sh
# checks/m8.sh — milestone M8 acceptance check: Danm8ku plays.
#   title shows: a >= 5-row logo block (danm8ku.8o title_screen draws 8x8
#   sprites from vb=11 to vb=20 -> half-row lines 5..13 of the 16); stars are
#   allowed — the posttitle starfield (danm8ku.8o 95-115) lights y 0-9 and
#   21-31 while the game waits for the start key, so the logo-only empty-band
#   premise is unsatisfiable at GOAL's 1000 instr/frame (m8-conflict ruling);
#   a logo-less title (no block) fails. A key (W) starts it and the screen
#   animates in the early play window (bullet/enemy waves move every 0.3 s;
#   the ship dies within ~1-1.5 s at GOAL's 1000 instr/frame — the liveness
#   window is early play, measured 2026-12-14), A and D act on the screen,
#   and after a hit the game waits for a key (unattended screen goes static
#   while the game screen is still drawn, then a key makes it change again —
#   a crash or a freeze fails the liveness guards).
# Convention: checks/README.md (tmux with explicit size). POSIX sh only (dash).
# Exits 0 exactly while M8 is met; on failure prints one "M8 not met: <reason>"
# line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/danm8ku.ch8"
SESSION=m8-play
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-m8-XXXXXX") || exit 1

cleanup() {
    tmux kill-session -t "$SESSION" 2>/dev/null || true
    rm -rf "$DIR"
}
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m8.sh: M8 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v tmux    >/dev/null 2>&1 || fail "tmux not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# title geometry from the capture: the longest contiguous run of picture rows
# is the logo block (danm8ku.8o title_screen: 8x8 sprites over half-row lines
# 5..13). The gate below uses only the block's row count — the posttitle
# starfield extends the block with stars (m8-conflict ruling), so the old
# empty-band geometry is not asserted. A logo-less title (no block) fails.
title_geom() {
    python3 - "$1" <<'EOF'
import sys
lines = open(sys.argv[1], encoding='utf-8', errors='replace').read().splitlines()
lit = [any(c in "▀▄█" for c in l) for l in lines]
best = cur = start = beststart = 0
for i, v in enumerate(lit):
    if v:
        cur = cur + 1 if cur else 1
        if cur == 1:
            start = i
        if cur > best:
            best, beststart = cur, start
    else:
        cur = 0
above = beststart
below = len(lines) - (beststart + best)
# status line and margins below the picture contain no block chars; the title
# screen's own blank half-rows 14-15 give >= 2 below the block.
print(best, above, below)
EOF
}
alive() {
    case "$(tmux capture-pane -p -t "$SESSION" 2>/dev/null)" in
        *APP-EXITED*) fail "the app exited early (crash/halt) — not playing" ;;
    esac
}

tmux kill-session -t "$SESSION" 2>/dev/null || true
tmux new-session -d -s "$SESSION" -x 100 -y 40 "$BIN $ROM; echo APP-EXITED; sleep 120" ||
    fail "tmux new-session failed"
sleep 2
tmux capture-pane -p -t "$SESSION" > "$DIR/title.txt" 2>/dev/null || fail "capture title"
alive

# title geometry: a >= 5-row logo block (the logo drawn as in danm8ku.8o);
# stars allowed — the posttitle starfield (danm8ku.8o 95-115) lights y 0-9
# and 21-31 while the game waits for the start key, so the block is gated on
# its size alone (m8-conflict ruling). A logo-less title (no block) fails.
set -- $(title_geom "$DIR/title.txt")
[ "$1" -ge 5 ] ||
    fail "title logo block is $1 picture row(s), want >= 5 (logo not drawn as in danm8ku.8o)"

# a key starts it, and the game is alive: the screen animates in the early
# play window (ship + bullet/enemy waves move — measured 2026-12-14: sprites
# change every 0.3 s from 0.3 s to 1.2 s after start; the ship dies within
# ~1-1.5 s at GOAL's 1000 instr/frame, so the liveness window is early play,
# not the 3 s unattended window the stale leg sampled — m8-conflict class).
tmux send-keys -t "$SESSION" w || fail "send-keys w"
sleep 0.4
tmux capture-pane -p -t "$SESSION" > "$DIR/w1.txt" 2>/dev/null || fail "capture w1"
alive
sleep 0.5
tmux capture-pane -p -t "$SESSION" > "$DIR/w2.txt" 2>/dev/null || fail "capture w2"
alive
cmp -s "$DIR/w1.txt" "$DIR/w2.txt" && fail "no bullet-wave movement (screen frozen)"
sleep 0.6
tmux capture-pane -p -t "$SESSION" > "$DIR/start.txt" 2>/dev/null || fail "capture start"
alive
cmp -s "$DIR/title.txt" "$DIR/start.txt" && fail "a key did not start the game (screen unchanged)"

hold() {
    i=1
    while [ $i -le 10 ]; do
        tmux send-keys -t "$SESSION" "$1" || fail "send-keys $1"
        sleep 0.07
        i=$((i + 1))
    done
}
hold a
sleep 0.6
tmux capture-pane -p -t "$SESSION" > "$DIR/left.txt" 2>/dev/null || fail "capture left"
alive
hold d
sleep 0.6
tmux capture-pane -p -t "$SESSION" > "$DIR/right.txt" 2>/dev/null || fail "capture right"
alive
cmp -s "$DIR/start.txt" "$DIR/left.txt" && fail "ship did not move with A"
cmp -s "$DIR/left.txt" "$DIR/right.txt" && fail "ship did not move with D"

# after a hit the game waits for a key: unattended screen goes static while the
# game screen is still drawn, then a key makes it change again.
static=no
prev=$(cat "$DIR/right.txt")
i=1
while [ $i -le 15 ]; do
    sleep 2
    cap=$(tmux capture-pane -p -t "$SESSION" 2>/dev/null) || fail "capture poll"
    alive
    n=$(printf '%s\n' "$cap" | grep -c '[▀▄█]')
    [ "$n" -ge 3 ] || fail "game screen went blank while waiting"
    if [ "$cap" = "$prev" ]; then
        static=yes
        break
    fi
    prev=$cap
    i=$((i + 1))
done
[ "$static" = yes ] || fail "ship never hit / game never waits for a key within 30s"
tmux send-keys -t "$SESSION" w || fail "send-keys after hit"
sleep 1.5
cap=$(tmux capture-pane -p -t "$SESSION" 2>/dev/null) || fail "capture after hit-key"
alive
[ "$cap" != "$prev" ] || fail "game frozen after the hit (does not wait for a key)"

exit 0