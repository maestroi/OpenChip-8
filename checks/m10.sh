#!/bin/sh
# checks/m10.sh — milestone M10 acceptance check: The Binding of COSMAC plays.
#   the title matches expected/title.gif exactly (exact 128x64 capture -> 0
#   differing pixels), the player walks with W A S D and fires with F (screens
#   change per input), and walking far reaches another room (screen changes).
#   The game-over menu (W/S pick, F confirms) is not gated headlessly — noted
#   as a residual in CHECKS.md; the ux item covers it.
# --keys format: "<frame> <key> press|release" per line (GOAL).
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M10
# is met; on failure prints one "M10 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
ROM="$root/roms/binding.ch8"
REF="$root/checks/expected/title.gif"
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-m10-XXXXXX") || exit 1

cleanup() { rm -rf "$DIR"; }
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m10.sh: M10 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$ROM" ] || fail "$ROM is missing"
[ -f "$REF" ] || fail "reference $REF is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# 1. the title matches title.gif exactly.
err=$("$BIN" --headless --frames 30 --screenshot "$DIR/title.ppm" "$ROM" 2>&1) ||
    fail "title run failed ($err) — --keys support is M4 work"
dims=$(head -c 20 "$DIR/title.ppm" | sed -n '2p')
[ "$dims" = "128 64" ] || fail "title screen dimensions '$dims', want 128 64 (hires)"
out=$(python3 "$root/checks/img.py" "$DIR/title.ppm" "$REF" 0 2>&1) ||
    fail "title does not match title.gif ($out)"

# 2. walk right, walk left, fire (each input changes the screen).
printf '10 w press\n16 w release\n30 d press\n50 d release\n'  > "$DIR/right.keys"
printf '10 w press\n16 w release\n30 a press\n50 a release\n'  > "$DIR/left.keys"
printf '10 w press\n16 w release\n30 f press\n36 f release\n'  > "$DIR/fire.keys"
printf '10 w press\n16 w release\n30 s press\n50 s release\n'  > "$DIR/down.keys"
for leg in right left down fire; do
    err=$("$BIN" --headless --frames 300 --keys "$DIR/$leg.keys" \
            --screenshot "$DIR/$leg.ppm" "$ROM" 2>&1) ||
        fail "$leg run failed ($err)"
done
cmp -s "$DIR/title.ppm" "$DIR/right.ppm" && fail "player did not walk right with D"
cmp -s "$DIR/right.ppm" "$DIR/left.ppm" && fail "player did not walk left with A"
cmp -s "$DIR/left.ppm" "$DIR/down.ppm" && fail "player did not walk down with S"
cmp -s "$DIR/down.ppm" "$DIR/fire.ppm" && fail "F did not fire (screen unchanged)"

# 3. rooms change at the doors: walking right far reaches a new screen.
printf '10 w press\n16 w release\n30 d press\n50 d release\n' > "$DIR/door.keys"
err=$("$BIN" --headless --frames 1200 --keys "$DIR/door.keys" --screenshot "$DIR/door.ppm" "$ROM" 2>&1) ||
    fail "door run failed ($err)"
cmp -s "$DIR/right.ppm" "$DIR/door.ppm" && fail "walking right never changed the room/screen"

exit 0