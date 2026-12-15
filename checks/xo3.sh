#!/bin/sh
# checks/xo3.sh — milestone M3 acceptance check: 8-scrolling passes as XO-CHIP.
#   The suite's scrolling menu is nested: platform (1 = SUPER-CHIP, 2 = XO-CHIP
#   — the test applies to those two platforms only, per the suite README), then
#   resolution (1 = lores, 2 = hires); SCHIP lores adds a modern/legacy pick.
#   The suite README's forced-value numbers name the same selections (1/2 =
#   SCHIP lores modern/legacy, 3 = SCHIP hires, 4 = XO lores, 5 = XO hires) but
#   the 0x1FF force slot sits outside the ROM file's load range (the program
#   loads at 0x200) and the CLI has no memory-poke flag, so the gate drives the
#   graphical menu — option 2 then 1 (lores, the forced value 4's selection)
#   and option 2 then 2 (hires, the forced value 5's selection). Each pick is
#   held >=90 frames (the menu's scan loop only starts after the opening draw
#   and each choice waits for a RELEASE — the m5/m6 timing lesson).
#   Pass gate: lores screen matches expected/lores-scrolling-xo.png and hires
#   matches expected/hires-scrolling-xo.png, tolerance 64 differing pixels at
#   PPM resolution — measured fail scale 254/2048 (lores) and 332/8192 (hires)
#   when a non-XO platform runs the XO test (arrows outside their boxes), so 64
#   keeps a 4-5x margin below any real scrolling failure while allowing small
#   renderer noise on the pass screen.
#   Re-record 2026-12-15 (M3): the previous references were the suite's cached
#   SUPER-CHIP pass screens (the suite publishes no XO scrolling picture; its
#   README labels lores-scrolling.png "Result of the scrolling test for lores
#   SUPER-CHIP"), so no faithful XO run could pass them (measured 190/2048).
#   The new references come from checks/xo3_ref.py — an independent simulator
#   (no chip8-core code) that first reproduces the suite's published
#   lores-scrolling.png at 0/2048, then renders the ROM's XO routines; the
#   same simulator's XO screens match this build's output 0/2048 (lores) and
#   0/8192 (hires). Comparison logic and tolerance are unchanged.
# --keys format: "<frame> <key> press|release" per line (GOAL).
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M3
# is met; on failure prints one "M3 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/8-scrolling.ch8"
REFL="$root/checks/expected/lores-scrolling-xo.png"
REFH="$root/checks/expected/hires-scrolling-xo.png"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-xo3-XXXXXX") || exit 1

cleanup() { rm -rf "$DIR"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/xo3.sh: M3 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ]  || fail "$ROM is missing"
[ -f "$REFL" ] || fail "reference $REFL is missing"
[ -f "$REFH" ] || fail "reference $REFH is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# menu baseline (no keys): the test runs must have progressed past this screen.
err=$("$BIN" --headless --frames 240 --screenshot "$DIR/menu.ppm" "$ROM" 2>&1) ||
    fail "menu baseline run failed ($err)"

# XO-CHIP lores leg: menu 2 (XO-CHIP) then 1 (lores).
printf '10 2 press\n100 2 release\n120 1 press\n210 1 release\n' > "$DIR/lores.keys"
err=$("$BIN" --headless --frames 3600 --platform xochip --keys "$DIR/lores.keys" \
        --screenshot "$DIR/lores.ppm" "$ROM" 2>&1) ||
    fail "8-scrolling XO lores run failed ($err)"
dims=$(head -c 20 "$DIR/lores.ppm" | sed -n '2p')
[ "$dims" = "64 32" ] || fail "lores leg: dimensions '$dims', want 64 32"
cmp -s "$DIR/lores.ppm" "$DIR/menu.ppm" &&
    fail "lores leg: screen still the menu (options 2/1 did not run the test)"
out=$(python3 "$root/checks/img.py" "$DIR/lores.ppm" "$REFL" 64 2>&1) ||
    fail "lores scrolling screen does not match lores-scrolling-xo.png ($out)"

# XO-CHIP hires leg: menu 2 (XO-CHIP) then 2 (hires).
printf '10 2 press\n100 2 release\n120 2 press\n210 2 release\n' > "$DIR/hires.keys"
err=$("$BIN" --headless --frames 3600 --platform xochip --keys "$DIR/hires.keys" \
        --screenshot "$DIR/hires.ppm" "$ROM" 2>&1) ||
    fail "8-scrolling XO hires run failed ($err)"
dims=$(head -c 20 "$DIR/hires.ppm" | sed -n '2p')
[ "$dims" = "128 64" ] || fail "hires leg: dimensions '$dims', want 128 64 (XO 00FF hires)"
cmp -s "$DIR/hires.ppm" "$DIR/menu.ppm" &&
    fail "hires leg: screen still the menu (options 2/2 did not run the test)"
lit=$(python3 - "$DIR/hires.ppm" "$root" <<'EOF'
import sys
sys.path.insert(0, sys.argv[2] + '/checks')
import img
g = img._load_ppm(sys.argv[1])
print(sum(1 for row in g for px in row if img._luma_bin(px)))
EOF
) || fail "hires screenshot unreadable"
[ "$lit" -gt 0 ] || fail "hires screen is blank (no arrows/boxes drawn)"
out=$(python3 "$root/checks/img.py" "$DIR/hires.ppm" "$REFH" 64 2>&1) ||
    fail "hires scrolling screen does not match hires-scrolling-xo.png ($out)"

exit 0