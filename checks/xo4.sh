#!/bin/sh
# checks/xo4.sh — milestone M4 acceptance check: Chicken Scratch plays in colour.
#   roms/chickenScratch.ch8 (John Earnest, Octojam 7, XO-CHIP hires) must be
#   listed in the ROM list as platform XO-CHIP, and a headless --keys script
#   (programs.json howto: key 6 starts, keys 5 7 8 9 move) must produce a
#   128x64 PPM whose title screen carries the card palette and whose gameplay
#   screen is the game's brown/orange palette on its #D5A08C background
#   (GOAL.md / programs.json: bg #D5A08C, fill #7C4300, fill2/blend #FD8100),
#   changing when the keys are pressed.
#   title-card.png is a 128x96 promo card (pink banner + game-palette art
#   strip), not a 128x64 screen, so like m9's square.png (230x136) it is a
#   layout reference compared for information only; the gated legs are the
#   structural ones (dims, palette, start/response, list entry).
# Red-first: the ROM is not in roms/ yet (M4 adds it), so this exits 1 today
# and turns green exactly when M4 lands.
# --keys format: "<frame> <key> press|release" per line (GOAL).
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M4
# is met; on failure prints one "M4 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/chickenScratch.ch8"
CARD="$root/checks/expected/title-card.png"
GIF="$root/checks/expected/gameplay.gif"
S1=xo4-list
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-xo4-XXXXXX") || exit 1

cleanup() {
    tmux kill-session -t "$S1" 2>/dev/null || true
    rm -rf "$DIR"
}
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/xo4.sh: M4 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
command -v tmux    >/dev/null 2>&1 || fail "tmux not installed"
[ -f "$ROM" ]  || fail "$ROM is missing"
[ -f "$CARD" ] || fail "reference $CARD is missing"
[ -f "$GIF" ]  || fail "reference $GIF is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# palette gate helper: every pixel in the allowed set (argv[3], comma-separated
# hex); argv[4] = full also requires the bg (first) and fill (second) colours
# to be present — certain for gameplay (gameplay.gif shows both), not assumed
# for the title card.
palette() {
    python3 - "$1" "$2" "$3" "${4:-subset}" <<'EOF'
import sys
sys.path.insert(0, sys.argv[2] + '/checks')
import img
g = img._load_ppm(sys.argv[1])
hexes = sys.argv[3].split(',')
allowed = {tuple(bytes.fromhex(c)) for c in hexes}
cols = {px for row in g for px in row}
bad = cols - allowed
print("checks/xo4.sh: colours: %s"
      % sorted('#%02X%02X%02x' % c for c in cols))
if bad:
    print("checks/xo4.sh: off-palette colours: %s"
          % sorted('#%02X%02X%02x' % c for c in bad))
    sys.exit(1)
if sys.argv[4] == 'full':
    bg = tuple(bytes.fromhex(hexes[0]))
    fill = tuple(bytes.fromhex(hexes[1]))
    if bg not in cols or fill not in cols:
        print("checks/xo4.sh: missing background (%s) or fill (%s) colour"
              % ('#%02X%02X%02x' % bg, '#%02X%02X%02x' % fill))
        sys.exit(1)
EOF
}

# 1. title card in hires, on the card's palette.
err=$("$BIN" --headless --frames 60 --platform xochip --screenshot "$DIR/title.ppm" \
        "$ROM" 2>&1) ||
    fail "title run failed ($err)"
dims=$(head -c 20 "$DIR/title.ppm" | sed -n '2p')
[ "$dims" = "128 64" ] || fail "title screen dimensions '$dims', want 128 64 (hires)"
palette "$DIR/title.ppm" "$root" "D5A08C,7C4300,FD8100,F0BFC1" ||
    fail "title screen is not the card palette (see colours printed above)"
# informational: the card is 128x96 (promo art), not a screen — layout only.
python3 "$root/checks/img.py" "$DIR/title.ppm" "$CARD" 8192 || true
python3 "$root/checks/img.py" "$DIR/title.ppm" "$GIF" 2048 || true

# 2. key 6 starts, keys 5 7 8 9 move: the screen changes and stays in the
#    gameplay palette (bg + fill present, no pink banner left).
printf '10 6 press\n100 6 release\n130 5 press\n160 5 release\n200 7 press\n230 7 release\n270 8 press\n300 8 release\n340 9 press\n370 9 release\n' > "$DIR/play.keys"
err=$("$BIN" --headless --frames 1800 --platform xochip --keys "$DIR/play.keys" \
        --screenshot "$DIR/play.ppm" "$ROM" 2>&1) ||
    fail "play run failed ($err)"
dims=$(head -c 20 "$DIR/play.ppm" | sed -n '2p')
[ "$dims" = "128 64" ] || fail "play screen dimensions '$dims', want 128 64"
cmp -s "$DIR/title.ppm" "$DIR/play.ppm" &&
    fail "key 6 / 5 7 8 9 did not start or move the chicken (screen unchanged)"
palette "$DIR/play.ppm" "$root" "D5A08C,7C4300,FD8100" full ||
    fail "gameplay screen is not the game palette (see colours printed above)"

# 3. listed in the ROM list as platform XO-CHIP.
tmux kill-session -t "$S1" 2>/dev/null || true
tmux new-session -d -s "$S1" -x 100 -y 40 "$BIN; echo APP-EXITED; sleep 120" ||
    fail "tmux new-session (list) failed"
sleep 1.5
cap=$(tmux capture-pane -p -t "$S1" 2>/dev/null) || fail "capture list"
case "$cap" in
    *APP-EXITED*) fail "the no-args list exited instead of showing the ROM list" ;;
esac
printf '%s' "$cap" | grep -qi 'chicken scratch' ||
    fail "ROM list does not show Chicken Scratch"
printf '%s' "$cap" | grep -Eqi 'xo-?chip' ||
    fail "ROM list does not show an XO-CHIP platform"
tmux send-keys -t "$S1" q || fail "send-keys q"
sleep 0.5
tmux kill-session -t "$S1" 2>/dev/null || true

exit 0