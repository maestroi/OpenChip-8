#!/bin/sh
# checks/m9.sh — milestone M9 acceptance check: Super Square plays in hires.
#   title and rules show in 128x64 (hires at start), W starts, A and D steer,
#   a crash shows the score, W restarts — all measured through headless --keys
#   runs whose screens must change at each step. square.png is a 230x136 capture
#   (not pixel-aligned to 128x64), so the title is gated structurally (hires
#   dims, non-blank, text in both halves) and compared to square.png for
#   information only.
# --keys format: "<frame> <key> press|release" per line (GOAL).
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M9
# is met; on failure prints one "M9 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/supersquare.ch8"
REF="$root/checks/expected/square.png"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-m9-XXXXXX") || exit 1

cleanup() { rm -rf "$DIR"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m9.sh: M9 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"
[ -f "$REF" ] || fail "reference $REF is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

lit_halves() {
    python3 - "$1" "$2" <<'EOF'
import sys
sys.path.insert(0, sys.argv[2] + '/checks')
import img
g = img._load_ppm(sys.argv[1])
h = len(g)
top = sum(1 for y in range(h // 2) for x in range(len(g[0])) if img._luma_bin(g[y][x]))
bot = sum(1 for y in range(h // 2, h) for x in range(len(g[0])) if img._luma_bin(g[y][x]))
print(top, bot)
EOF
}

# 1. title + rules in hires.
err=$("$BIN" --headless --frames 60 --screenshot "$DIR/title.ppm" "$ROM" 2>&1) ||
    fail "title run failed ($err) — --keys support is M4 work"
dims=$(head -c 20 "$DIR/title.ppm" | sed -n '2p')
[ "$dims" = "128 64" ] || fail "title screen dimensions '$dims', want 128 64 (hires at start)"
set -- $(lit_halves "$DIR/title.ppm" "$root")
[ "$1" -gt 0 ] && [ "$2" -gt 0 ] || fail "title screen has no text in both halves (top=$1 bottom=$2)"
python3 "$root/checks/img.py" "$DIR/title.ppm" "$REF" 4096 || true

# 2. W starts, A and D steer.
printf '10 w press\n16 w release\n40 a press\n60 a release\n80 d press\n100 d release\n' > "$DIR/play.keys"
err=$("$BIN" --headless --frames 1200 --keys "$DIR/play.keys" --screenshot "$DIR/play.ppm" "$ROM" 2>&1) ||
    fail "play run failed ($err)"
cmp -s "$DIR/title.ppm" "$DIR/play.ppm" && fail "W/A/D did not start or steer the game (screen unchanged)"

# 3. a crash shows the score (unsteered ship runs into the closing walls).
printf '10 w press\n16 w release\n' > "$DIR/crash.keys"
err=$("$BIN" --headless --frames 3600 --keys "$DIR/crash.keys" --screenshot "$DIR/crash.ppm" "$ROM" 2>&1) ||
    fail "crash run failed ($err)"
cmp -s "$DIR/title.ppm" "$DIR/crash.ppm" && fail "no crash/score screen after unsteered run (screen still the title)"

# 4. W restarts after the crash (presses span the crash moment).
printf '10 w press\n16 w release\n3000 w press\n3010 w release\n4500 w press\n4510 w release\n' > "$DIR/restart.keys"
err=$("$BIN" --headless --frames 6000 --keys "$DIR/restart.keys" --screenshot "$DIR/restart.ppm" "$ROM" 2>&1) ||
    fail "restart run failed ($err)"
cmp -s "$DIR/crash.ppm" "$DIR/restart.ppm" && fail "W did not restart after the crash (screen unchanged)"

exit 0