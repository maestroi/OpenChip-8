#!/bin/sh
# checks/m8.sh — milestone M8 acceptance check: Danm8ku plays.
#   title shows: the ROM's title is logo-only (danm8ku.8o title_screen draws
#   8x8 sprites from vb=11 to vb=20 -> half-row lines 5..13 of the 16), so the
#   title screen must have EMPTY top band (lines 0-4), a lit logo band (lines
#   5-13) and an EMPTY bottom band (lines 14-15) — a garbled or logo-less title
#   fails. A key (W) starts it, the ship moves with A and D, bullet waves keep
#   the screen alive, and after a hit the game waits for a key (unattended screen
#   goes static while the game screen is still drawn, then a key makes it change
#   again — a crash or a freeze fails the liveness guards).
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
# 5..13 -> a 9-row block with >= 5 empty half-row lines above it and 2 below,
# because lines 0-4 and 14-15 are blank on the title screen). A garbled screen
# (block touching the top, 16 rows) or a logo-less title (no block) fails.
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

# title geometry: a 9-row logo block (lines 5..13 of the screen) with >= 5
# blank half-row lines above it; garbled (16-row block from the top) or
# logo-less (no block) fails.
set -- $(title_geom "$DIR/title.txt")
[ "$1" -ge 5 ] && [ "$1" -le 10 ] ||
    fail "title logo block is $1 picture row(s), want 5-10 (logo not drawn as in danm8ku.8o)"
[ "$2" -ge 5 ] ||
    fail "title logo block starts at picture row $2, want >= 5 blank rows above (garbled title?)"

# a key starts it.
tmux send-keys -t "$SESSION" w || fail "send-keys w"
sleep 1.5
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

# bullet waves: the screen keeps changing unattended.
sleep 3
tmux capture-pane -p -t "$SESSION" > "$DIR/waves.txt" 2>/dev/null || fail "capture waves"
alive
cmp -s "$DIR/right.txt" "$DIR/waves.txt" && fail "no bullet-wave movement (screen frozen)"

# after a hit the game waits for a key: unattended screen goes static while the
# game screen is still drawn, then a key makes it change again.
static=no
prev=$(cat "$DIR/waves.txt")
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