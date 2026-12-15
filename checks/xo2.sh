#!/bin/sh
# checks/xo2.sh — milestone M2 acceptance check: 5-quirks passes as XO-CHIP.
#   The suite's menu option 3 (XO-CHIP; keypad hex 3 — the flat 1/2/3 menu per
#   the suite README; held >=90 frames because the menu's scan loop only starts
#   after the opening draw and menu-choose waits for a RELEASE, the
#   quirks-chip8-leg finding m5.sh records) is picked with --platform xochip:
#   the screen shows every quirk line checked — the checkmark column of the run
#   matches expected/quirks.png at reference resolution (x12, tolerance 8; the
#   thin glyphs survive only there, and the value column is platform-dependent
#   so the single reference cannot gate it; the full compare is printed for
#   information) — and the chip8/schip legs of ./checks/m5.sh stay green.
#   The test runs half in hires mode; the final screen is the 64x32 result.
# Red-first: XO-CHIP is not implemented yet, so this exits 1 today and turns
# green exactly when M2 lands.
# --keys format: "<frame> <key> press|release" per line (GOAL).
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M2
# is met; on failure prints one "M2 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/5-quirks.ch8"
REF="$root/checks/expected/quirks.png"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-xo2-XXXXXX") || exit 1

cleanup() { rm -rf "$DIR"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/xo2.sh: M2 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"
[ -f "$REF" ] || fail "reference $REF is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# menu baseline (short run, selection key only): the full run must have
# progressed past this screen.
printf '10 3 press\n' > "$DIR/menu.keys"
err=$("$BIN" --headless --frames 240 --platform xochip --keys "$DIR/menu.keys" \
        --screenshot "$DIR/menu.ppm" "$ROM" 2>&1) ||
    fail "menu baseline run failed ($err)"

# XO-CHIP leg: menu option 3, held long enough to be sampled.
printf '10 3 press\n100 3 release\n' > "$DIR/xo.keys"
err=$("$BIN" --headless --frames 7200 --platform xochip --keys "$DIR/xo.keys" \
        --screenshot "$DIR/xo.ppm" "$ROM" 2>&1) ||
    fail "5-quirks XO-CHIP run failed ($err)"

dims=$(head -c 20 "$DIR/xo.ppm" | sed -n '2p')
[ "$dims" = "64 32" ] || fail "screenshot dimensions '$dims', want 64 32"
cmp -s "$DIR/xo.ppm" "$DIR/menu.ppm" &&
    fail "screen still the menu (option 3 did not run the test)"
# every line checked, anchored to the reference: the checkmark glyphs are thin,
# so the run is upscaled x12 and its checkmark column (x >= 696 of the 768-wide
# reference) must match the binarized reference there; the value column is
# platform-dependent and is not gated (full compare printed for info).
python3 - "$DIR/xo.ppm" "$REF" "$root" <<'EOF' || fail "not every quirk line checked (checkmark column differs from quirks.png)"
import sys
sys.path.insert(0, sys.argv[3] + '/checks')
import img
ppm = img._binarize(img._load_ppm(sys.argv[1]))
ref = img._binarize(img.load(sys.argv[2]))
bad = 0
for y in range(384):
    for x in range(696, 768):
        if ppm[y // 12][x // 12] != ref[y][x]:
            bad += 1
print("checks/xo2.sh: checkmark-column diffs (x12): %d" % bad)
sys.exit(1 if bad > 8 else 0)
EOF
# informational: full-screen compare against the reference.
python3 "$root/checks/img.py" "$DIR/xo.ppm" "$REF" || true

# the chip8/schip legs of m5.sh stay green.
./checks/m5.sh >/dev/null 2>&1 || fail "checks/m5.sh legs are not green (chip8/schip)"

exit 0
