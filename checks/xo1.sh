#!/bin/sh
# checks/xo1.sh — milestone M1 acceptance check (XO-CHIP goal): the walking
# skeleton. --platform xochip is accepted and runs end to end: an unknown ROM
# runs grey (GOAL: background black, plane 1 light grey, plane 2 dark grey,
# both white — the spec leaves the exact greys to the implementation), headless
# still writes a P6 PPM (64x32), a bad platform name gives one error line and
# exit 1, and chip8/schip behave as today.
#   ACCEPTANCE M1 verbatim (debug binary): --headless --frames 60 --platform
#   xochip --screenshot o.ppm roms/7-beep.ch8 -> exit 0, first line P6, size
#   64 32. The 1000-instructions-per-frame pacing is a profile constant with no
#   headless observable (the CLI has no --speed flag; a PPM cannot show how many
#   instructions ran) — M2's behavioural gate carries the XO instruction
#   semantics; this gate carries M1's observable claims.
# Red-first: the platform is not implemented yet, so this exits 1 today and
# turns green exactly when M1 lands.
# --keys format not needed here. Convention: checks/README.md. POSIX sh only
# (dash). Exits 0 exactly while M1 is met; on failure prints one "M1 not met:
# <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
BEEP="$root/roms/7-beep.ch8"
LOGO="$root/roms/2-ibm-logo.ch8"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-xo1-XXXXXX") || exit 1

cleanup() { rm -rf "$DIR"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/xo1.sh: M1 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$BEEP" ] || fail "$BEEP is missing"
[ -f "$LOGO" ] || fail "$LOGO is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# 1. ACCEPTANCE M1 verbatim: an unknown ROM runs as XO-CHIP headless and the
# screenshot is a P6 64x32 PPM with full pixel data.
"$BIN" --headless --frames 60 --platform xochip --screenshot "$DIR/beep.ppm" \
    "$BEEP" >/dev/null 2>&1 ||
    fail "--platform xochip headless run failed (the platform is not accepted yet)"
magic=$(head -c 2 "$DIR/beep.ppm")
dims=$(head -c 20 "$DIR/beep.ppm" | sed -n '2p')
size=$(wc -c < "$DIR/beep.ppm" | tr -d ' ')
[ "$magic" = "P6" ]   || fail "screenshot magic '$magic', want P6"
[ "$dims" = "64 32" ] || fail "screenshot dimensions '$dims', want 64 32"
[ "$size" -ge 6157 ]  || fail "screenshot is $size bytes, want >= 6157 (header + 64*32*3 pixels)"

# 2. a bad platform name: exactly one error line, exit 1.
err=$("$BIN" --headless --frames 5 --platform nope --screenshot "$DIR/bad.ppm" "$BEEP" 2>&1)
rc=$?
[ "$rc" -eq 1 ] || fail "bad platform exits $rc, want 1 (output: $err)"
lines=$(printf '%s\n' "$err" | wc -l | tr -d ' ')
[ "$lines" -eq 1 ] || fail "bad platform prints $lines line(s), want 1 (output: $err)"

# 3. the unknown ROM runs grey: every pixel greyscale, the frame non-blank
# (plane 1 drew something), and at most the four documented palette colours
# (black, light grey, dark grey, white).
"$BIN" --headless --frames 60 --platform xochip --screenshot "$DIR/logo.ppm" \
    "$LOGO" >/dev/null 2>&1 || fail "xochip run of $LOGO failed"
python3 - "$DIR/logo.ppm" <<'EOF' || fail "xochip frame is not the grey palette (see the colours printed above)"
import sys
sys.path.insert(0, "checks")
import img
g = img._load_ppm(sys.argv[1])
cols = set()
for row in g:
    for px in row:
        cols.add(px)
print("checks/xo1.sh: distinct colours: %s"
      % sorted("#%02X%02X%02x" % c for c in cols))
bad = [c for c in cols if c[0] != c[1] or c[1] != c[2]]
blank = all(c == (0, 0, 0) for c in cols)
sys.exit(1 if bad or blank or len(cols) > 4 else 0)
EOF

# 4. chip8 and schip behave as today: the same ROM runs headless on both.
for plat in chip8 schip; do
    "$BIN" --headless --frames 60 --platform "$plat" --screenshot "$DIR/$plat.ppm" \
        "$LOGO" >/dev/null 2>&1 || fail "--platform $plat headless run failed"
    dims=$(head -c 20 "$DIR/$plat.ppm" | sed -n '2p')
    [ "$dims" = "64 32" ] || fail "$plat leg: dimensions '$dims', want 64 32"
done

exit 0
