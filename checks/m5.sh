#!/bin/sh
# checks/m5.sh — milestone M5 acceptance check: 5-quirks passes both ways.
#   --keys drives the ROM's own menu (5-quirks.8o: 1 = CHIP-8, 2 = SUPER-CHIP,
#   then 1 = MODERN / 2 = LEGACY), so the chip8 leg picks menu 1 and the schip
#   leg picks menu 2 then modern; --platform sets the interpreter's quirks to
#   match. Pass gate: every line checked — the checkmark column of the screen
#   must match the checkmark column of expected/quirks.png at reference
#   resolution (tolerance 8 px; the thin glyphs survive only there, and the
#   value column is platform-dependent so the single reference cannot gate it;
#   the full compare is printed for information). A failing platform shows
#   errors or no checkmarks and fails this gate.
# --keys format: "<frame> <key> press|release" per line (GOAL).
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M5
# is met; on failure prints one "M5 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/5-quirks.ch8"
REF="$root/checks/expected/quirks.png"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-m5-XXXXXX") || exit 1

cleanup() { rm -rf "$DIR"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m5.sh: M5 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"
[ -f "$REF" ] || fail "reference $REF is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# menu baseline (no keys): the run must have progressed past this menu screen.
printf '10 1 press\n' > "$DIR/menu.keys"
err=$("$BIN" --headless --frames 240 --screenshot "$DIR/menu.ppm" "$ROM" 2>&1) ||
    fail "menu baseline run failed ($err)"

# chip8 leg: menu 1; schip modern leg: menu 2 then 1 (MODERN). The menu's
# scan loop only starts once the opening draw is done (~frame 25+) and
# menu-choose waits for a RELEASE, so each pick needs a hold >=~90 frames
# (CHECKS.md quirks-chip8-leg: the old 6-frame hold is missed entirely —
# the run stays byte-identical to the no-key menu baseline).
printf '10 1 press\n100 1 release\n'             > "$DIR/chip8.keys"
printf '10 2 press\n110 2 release\n120 1 press\n230 1 release\n' > "$DIR/schip.keys"

err=$("$BIN" --headless --frames 7200 --platform chip8 --keys "$DIR/chip8.keys" \
        --screenshot "$DIR/chip8.ppm" "$ROM" 2>&1) ||
    fail "5-quirks chip8 run failed ($err)"
err=$("$BIN" --headless --frames 7200 --platform schip --keys "$DIR/schip.keys" \
        --screenshot "$DIR/schip.ppm" "$ROM" 2>&1) ||
    fail "5-quirks schip-modern run failed ($err)"

for leg in chip8 schip; do
    dims=$(head -c 20 "$DIR/$leg.ppm" | sed -n '2p')
    [ "$dims" = "64 32" ] || fail "$leg leg: screenshot dimensions '$dims', want 64 32"
    cmp -s "$DIR/$leg.ppm" "$DIR/menu.ppm" &&
        fail "$leg leg: screen still the menu (test did not run)"
    # every line checked, anchored to the reference: the checkmark glyphs are
    # thin (a 12x block majority would erase them at 64x32), so the run is
    # upscaled x12 and its checkmark column (x >= 696 of the 768-wide
    # reference) must match the binarized reference there; the value column is
    # platform-dependent and is not gated (full compare printed for info).
    python3 - "$DIR/$leg.ppm" "$REF" "$root" <<'EOF' || fail "$leg leg: not every line checked (checkmark column differs from quirks.png)"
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
print("checks/m5.sh: checkmark-column diffs (x12): %d" % bad)
sys.exit(1 if bad > 8 else 0)
EOF
    # informational: full-screen compare against the reference.
    python3 "$root/checks/img.py" "$DIR/$leg.ppm" "$REF" || true
done

exit 0