#!/bin/sh
# checks/m3.sh — milestone M3 acceptance check: 3-corax+ and 4-flags reach their
# pass screens (all checkmarks), headless, matching corax+.png and flags.png.
# Convention for m1.sh–m12.sh: checks/README.md. POSIX sh only (dash).
# Exits 0 exactly while M3 is met; on failure prints one "M3 not met: <reason>"
# line on stderr and exits 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
PPM=$(mktemp "${TMPDIR:-/tmp}/checks-m3-XXXXXX") || exit 1

cleanup() { rm -f "$PPM"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m3.sh: M3 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$root/checks/expected/corax+.png" ] || fail "reference corax+.png is missing"
[ -f "$root/checks/expected/flags.png" ] || fail "reference flags.png is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# Both test ROMs: headless long enough to reach the pass screen; the Timendus
# pictures are exact 12x captures, so a correct pass screen diffs 0 pixels.
for pair in "3-corax+.ch8 corax+.png" "4-flags.ch8 flags.png"; do
    rom=${pair%% *}
    ref=${pair#* }
    [ -f "$root/roms/$rom" ] || fail "rom $rom is missing"
    [ -f "$root/checks/expected/$ref" ] || fail "reference $ref is missing"
    err=$("$BIN" --headless --frames 3600 --screenshot "$PPM" "$root/roms/$rom" 2>&1) ||
        fail "$rom: headless run failed ($err)"
    dims=$(head -c 20 "$PPM" | sed -n '2p')
    [ "$dims" = "64 32" ] || fail "$rom: screenshot dimensions '$dims', want 64 32"
    out=$(python3 "$root/checks/img.py" "$PPM" "$root/checks/expected/$ref" 0 2>&1) ||
        fail "$rom: pass screen does not match $ref ($out)"
done

exit 0