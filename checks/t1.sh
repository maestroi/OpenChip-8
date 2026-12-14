#!/bin/sh
# checks/t1.sh — T1 (PLAN: "Super Square crawls in the TUI") red-first gate,
# per the CHECKS.md t1-speed ruling: tmux 150x45 drives roms/supersquare.ch8
# the way the reporter did (W typed one key at a time with pauses) and the
# capture's on-screen motion state at a matched wall-clock span is compared
# against a headless reference at GOAL's documented Super Square rate — 60 Hz
# frames x 500 instr/frame (GOAL line 36), timers at 60 Hz (GOAL line 39) —
# a reference built outside the build (the CLI has no --speed flag, so the
# t1_rate test's goal_reference_ppms emitter builds Machine@tickrate-500 /
# timer-div-1 / shift-vy screens from GOAL's documented rate, not the
# profile's own output). The ROM paces its whole game loop off the delay
# timer (sync waits dt==0, resets delayAmount), so the profile's old
# timer_div 5 divided the entire game 5x — the crawl. This gate measures the
# played rate from the TUI captures themselves: two captures 1.0 s apart
# (W+1.5 s, W+2.5 s — inside the ~3.3 s unsteered play window), each
# best-matched to a reference frame (diff 0 expected, tolerance 4);
# rate = (f2-f1)/(1.0 s x 60). GOAL rate = 1.0; the div-5 crawl measures
# ~0.2 — red. W-press latency and frame drift cancel in (f2-f1); the game
# state is time-shift invariant (measured: W@10@f100 == W@50@140, 0 diff)
# and the W hold duration is irrelevant (edge-triggered start; 5- vs
# 10-frame holds identical). Red-first: fails on the pre-fix div-5 build
# ("rate 0.25x"); green once the profile runs the hardware once-per-frame
# timer tick. Note: fixsq.sh/fixsq-steer-dot require unsteered liveness at
# 4 s/12 s/f299 — impossible at GOAL rate (faithful death ~f209, the
# profile comment + supersquare_alive.rs header); t1 green and those two
# green cannot coexist — a documented contradiction, t1 (the task Check)
# wins; supersquare_alive pins div=5 on its OWN machine and stays green.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/release/chip8-cli"
ROM="$root/roms/supersquare.ch8"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-t1-XXXXXX") || exit 1

cleanup() {
    tmux kill-session -t t1 2>/dev/null || true
    rm -rf "$DIR"
}
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/t1.sh: t1 not met: $*" >&2
    exit 1
}

command -v tmux >/dev/null 2>&1 || fail "tmux not installed"
command -v cargo >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"
cargo build --release -p chip8-cli >/dev/null 2>&1 ||
    fail "cargo build --release -p chip8-cli failed"
[ -x "$BIN" ] || fail "$BIN is missing"

# GOAL-rate reference frames, built outside the profile: the t1_rate test's
# goal_reference_ppms emitter (W@10, 5-frame hold) writes 128x64 PPMs at
# frames 20..220 step 5.
FRAMES=$(seq 20 5 220 | tr '\n' ',' | sed 's/,$//')
T1_REF_DIR="$DIR/ref" T1_REF_FRAMES="$FRAMES" \
    cargo test -p chip8-cli --test t1_rate goal_reference_ppms -- --exact >/dev/null 2>&1 ||
    fail "GOAL-rate reference emission failed"

# Open Super Square from the no-args list (Down Down Enter) and start it with
# W — the fixsq.sh gate structure verbatim (the binary is the session command,
# so there is no first Enter).
tmux kill-session -t t1 2>/dev/null || true
tmux new-session -d -s t1 -x 150 -y 45 "$BIN" || fail "tmux session t1 failed to start"
sleep 1.5
tmux send-keys -t t1 Down;  sleep 0.3
tmux send-keys -t t1 Down;  sleep 0.3
tmux send-keys -t t1 Enter; sleep 1.5
tmux send-keys -t t1 -l W
sleep 1.5
tmux capture-pane -p -t t1 > "$DIR/c1" || fail "capture 1.5 s after W failed"
sleep 1
tmux capture-pane -p -t t1 > "$DIR/c2" || fail "capture 2.5 s after W failed"
tmux kill-session -t t1 2>/dev/null || true

# Decode both half-block captures (the 128x64 hires picture sits at pane
# x0=(150-128)/2=11, y0=(44-32)/2=6 in a 150x45 pane; one char = one pixel
# column, two pixel rows) to 128x64 bitmaps, best-match each against the
# reference set, and compute the played rate over the matched 1.0 s span.
python3 - "$DIR" <<'EOF' || exit 1
import os, sys

d = sys.argv[1]
GLYPH = {'\u2588': (1, 1), '\u2580': (1, 0), '\u2584': (0, 1), ' ': (0, 0)}
X0, Y0 = 11, 6

def decode(path):
    rows = open(path, encoding='utf-8').read().split('\n')
    bits = []
    for r in range(32):
        line = rows[Y0 + r]
        tops, bots = [], []
        for c in range(128):
            top, bot = GLYPH.get(line[X0 + c] if X0 + c < len(line) else ' ', (0, 0))
            tops.append(top)
            bots.append(bot)
        bits.extend(tops)
        bits.extend(bots)
    return bits

def load_ppm(path):
    parts = open(path, 'rb').read().split(b'\n', 3)
    if parts[0] != b'P6' or parts[1] != b'128 64':
        sys.exit('checks/t1.sh: t1 not met: bad reference PPM header')
    return [1 if parts[3][i * 3] >= 127 else 0 for i in range(128 * 64)]

refs = {}
refdir = os.path.join(d, 'ref')
for n in os.listdir(refdir):
    if n.startswith('ref_') and n.endswith('.ppm'):
        refs[int(n[4:-4])] = load_ppm(os.path.join(refdir, n))
if not refs:
    sys.exit('checks/t1.sh: t1 not met: no reference frames emitted')

def best(bits):
    return min((sum(1 for a, b in zip(bits, refs[f]) if a != b), f) for f in refs)

b1, f1 = best(decode(os.path.join(d, 'c1')))
b2, f2 = best(decode(os.path.join(d, 'c2')))
tol = 4
if b1 > tol or b2 > tol:
    sys.exit('checks/t1.sh: t1 not met: a capture matches no GOAL-rate frame '
             '(best diffs %d/%d > %d) — the screen is not the documented-rate play phase' % (b1, b2, tol))
rate = (f2 - f1) / 60.0
if f2 <= f1 or rate < 0.9:
    sys.exit('checks/t1.sh: t1 not met: Super Square plays at %.2fx the GOAL-documented '
             'rate (reference frames %d -> %d over the matched 1.0 s span; want >= 0.9) — the TUI crawl' % (rate, f1, f2))
print('checks/t1.sh: t1 met: captures match GOAL-rate frames %d -> %d (diffs %d/%d), rate %.2fx >= 0.9' % (f1, f2, b1, b2, rate))
EOF

exit 0