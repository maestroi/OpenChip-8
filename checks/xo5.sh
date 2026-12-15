#!/bin/sh
# checks/xo5.sh — milestone M5 acceptance check: Skyward plays in colour.
#   roms/skyward.ch8 (tann/Jackie Kircher, Octojam 3, XO-CHIP hires,
#   loadStoreQuirks per programs.json) must run headless as XO-CHIP: a
#   128x64 PPM whose start screen and gameplay screen carry the game palette
#   (GOAL.md / programs.json: bg #121212, fill #4B636F, fill2/blend #AF2D3D),
#   and the --keys script (programs.json howto: key 1 starts, keys 5 7 8 9
#   move; ACCEPTANCE: 1 starts, A/D move, W jumps, S throws spears) must
#   change the screen.
#   skyward.png is a 634x315 promo screenshot (two colours), not a 128x64
#   screen, so like m9's square.png it is a layout reference compared for
#   information only; the gated legs are the structural ones (dims, palette,
#   start/response).
# Red-first: the ROM is not in roms/ yet (M5 adds it), so this exits 1 today
# and turns green exactly when M5 lands.
# --keys format: "<frame> <key> press|release" per line (GOAL).
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M5
# is met; on failure prints one "M5 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/skyward.ch8"
REF="$root/checks/expected/skyward.png"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-xo5-XXXXXX") || exit 1

cleanup() { rm -rf "$DIR"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/xo5.sh: M5 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"
[ -f "$REF" ] || fail "reference $REF is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# palette gate helper: every pixel in the allowed set (argv[3], comma-separated
# hex); argv[4] = full also requires the bg (first) and fill (second) colours
# to be present.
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
print("checks/xo5.sh: colours: %s"
      % sorted('#%02X%02X%02x' % c for c in cols))
if bad:
    print("checks/xo5.sh: off-palette colours: %s"
          % sorted('#%02X%02X%02x' % c for c in bad))
    sys.exit(1)
if sys.argv[4] == 'full':
    bg = tuple(bytes.fromhex(hexes[0]))
    fill = tuple(bytes.fromhex(hexes[1]))
    if bg not in cols or fill not in cols:
        print("checks/xo5.sh: missing background (%s) or fill (%s) colour"
              % ('#%02X%02X%02x' % bg, '#%02X%02X%02x' % fill))
        sys.exit(1)
EOF
}

# 1. start screen in hires, on the game palette.
err=$("$BIN" --headless --frames 60 --platform xochip --screenshot "$DIR/start.ppm" \
        "$ROM" 2>&1) ||
    fail "start run failed ($err)"
dims=$(head -c 20 "$DIR/start.ppm" | sed -n '2p')
[ "$dims" = "128 64" ] || fail "start screen dimensions '$dims', want 128 64 (hires)"
palette "$DIR/start.ppm" "$root" "121212,4B636F,AF2D3D" ||
    fail "start screen is not the game palette (see colours printed above)"
# informational: skyward.png is a 634x315 promo capture, not a screen — layout
# only (the reference's two colours are bg + fill; no pixel-exact claim).
python3 "$root/checks/img.py" "$DIR/start.ppm" "$REF" 20480 || true

# 2. key 1 starts, keys 7/9 (A/D) move, 5 (W) jumps: the screen changes and
#    stays in the game palette with bg + fill both drawn.
printf '10 1 press\n100 1 release\n130 7 press\n160 7 release\n200 9 press\n230 9 release\n270 5 press\n300 5 release\n' > "$DIR/play.keys"
err=$("$BIN" --headless --frames 1800 --platform xochip --keys "$DIR/play.keys" \
        --screenshot "$DIR/play.ppm" "$ROM" 2>&1) ||
    fail "play run failed ($err)"
dims=$(head -c 20 "$DIR/play.ppm" | sed -n '2p')
[ "$dims" = "128 64" ] || fail "play screen dimensions '$dims', want 128 64"
cmp -s "$DIR/start.ppm" "$DIR/play.ppm" &&
    fail "key 1 / 7 9 5 did not start or move Amy (screen unchanged)"
palette "$DIR/play.ppm" "$root" "121212,4B636F,AF2D3D" full ||
    fail "gameplay screen is not the game palette (see colours printed above)"
python3 "$root/checks/img.py" "$DIR/play.ppm" "$REF" 20480 || true

exit 0