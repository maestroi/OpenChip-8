#!/bin/sh
# checks/m6.sh — milestone M6 acceptance check: SUPER-CHIP scrolling proven.
#   lores modern: 8-scrolling's menu (8-scrolling.8o: 1 = SUPER-CHIP, 1 = lores,
#   1 = modern) via --keys, screen must match expected/lores-scrolling.png
#   exactly (exact 12x capture -> 0 differing pixels).
#   hires: menu 1 then 2 (hires); the screen must be the 128x64 hires PPM and
#   non-blank (the suite ships no hires picture in REFERENCES.md, so "arrows in
#   boxes" is gated for lores against the reference and the hires screen is
#   compared against the lores reference for information only).
# --keys format: "<frame> <key> press|release" per line (GOAL).
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M6
# is met; on failure prints one "M6 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/8-scrolling.ch8"
REF="$root/checks/expected/lores-scrolling.png"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-m6-XXXXXX") || exit 1

cleanup() { rm -rf "$DIR"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m6.sh: M6 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"
[ -f "$REF" ] || fail "reference $REF is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# menu: 1 (SUPER-CHIP) then 1 (lores) then 1 (modern) / 2 (hires). The
# menu's scan loop only starts after the opening draw and each choice waits
# for a RELEASE, so a 6-frame hold is gone before it is sampled (same fix
# the M5 item applied to m5.sh); >=90-frame holds reach the test screen.
printf '10 1 press\n100 1 release\n120 1 press\n210 1 release\n230 1 press\n320 1 release\n' > "$DIR/lores.keys"
printf '10 1 press\n100 1 release\n120 2 press\n210 2 release\n'                             > "$DIR/hires.keys"

err=$("$BIN" --headless --frames 3600 --platform schip --keys "$DIR/lores.keys" \
        --screenshot "$DIR/lores.ppm" "$ROM" 2>&1) ||
    fail "8-scrolling lores run failed ($err)"
dims=$(head -c 20 "$DIR/lores.ppm" | sed -n '2p')
[ "$dims" = "64 32" ] || fail "lores run: dimensions '$dims', want 64 32"
out=$(python3 "$root/checks/img.py" "$DIR/lores.ppm" "$REF" 0 2>&1) ||
    fail "lores scrolling screen does not match lores-scrolling.png ($out)"

err=$("$BIN" --headless --frames 3600 --platform schip --keys "$DIR/hires.keys" \
        --screenshot "$DIR/hires.ppm" "$ROM" 2>&1) ||
    fail "8-scrolling hires run failed ($err)"
dims=$(head -c 20 "$DIR/hires.ppm" | sed -n '2p')
[ "$dims" = "128 64" ] || fail "hires run: dimensions '$dims', want 128 64 (00FF hires)"
lit=$(python3 - "$DIR/hires.ppm" "$root" <<'EOF'
import sys
sys.path.insert(0, sys.argv[2] + '/checks')
import img
g = img._load_ppm(sys.argv[1])
print(sum(1 for row in g for px in row if img._luma_bin(px)))
EOF
) || fail "hires screenshot unreadable"
[ "$lit" -gt 0 ] || fail "hires screen is blank (no arrows/boxes drawn)"
# informational only: how the hires screen relates to the lores reference.
python3 "$root/checks/img.py" "$DIR/hires.ppm" "$REF" 2048 || true

exit 0