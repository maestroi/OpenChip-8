#!/bin/sh
# checks/m2.sh — milestone M2 acceptance check: 2-ibm-logo draws the IBM logo.
# Convention for m1.sh–m12.sh: checks/README.md. POSIX sh only (dash); ESC is
# printf '\033'. Expected screens are cached in checks/expected/ from
# REFERENCES.md. Exits 0 exactly while M2 is met; on failure prints one
# "M2 not met: <reason>" line on stderr and exits 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/2-ibm-logo.ch8"
REF="$root/checks/expected/ibm-logo.png"
PPM=$(mktemp "${TMPDIR:-/tmp}/checks-m2-XXXXXX") || exit 1

cleanup() { rm -f "$PPM"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m2.sh: M2 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"
[ -f "$REF" ] || fail "reference screen $REF is missing"

# 1. the workspace builds.
cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# 2. the ACCEPTANCE command: 60 frames headless, screenshot written.
err=$("$BIN" --headless --frames 60 --screenshot "$PPM" "$ROM" 2>&1) ||
    fail "headless run failed ($err)"
[ -s "$PPM" ] || fail "screenshot not written"

# 3. lores screen: 64x32 P6 PPM.
magic=$(head -c 2 "$PPM")
dims=$(head -c 20 "$PPM" | sed -n '2p')
[ "$magic" = "P6" ]   || fail "screenshot magic '$magic', want P6"
[ "$dims" = "64 32" ] || fail "screenshot dimensions '$dims', want 64 32"

# 4. the picture IS the reference: ibm-logo.png is an exact 12x capture of the
# 64x32 screen, so a correct render diffs 0 pixels after block-majority
# downscale (checks/README.md: measured against REFERENCES.md, not claimed).
out=$(python3 "$root/checks/img.py" "$PPM" "$REF" 0 2>&1) ||
    fail "IBM logo screen does not match ibm-logo.png ($out)"

exit 0