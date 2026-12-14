#!/bin/sh
# checks/m10.sh — milestone M10 acceptance check: The Binding of COSMAC plays.
#   the title's logo band matches expected/title.gif exactly (rows 20-43 of
#   the 128x64 capture -> 0 differing pixels; the CXNN noise bands, rows
#   0-13 and 52-63, are excluded — measured 2026-12-14: all 1705 full-frame
#   differences sit in those two bands, the logo band matches at 0 with
#   955==955 lit cells), the player walks with W A S D and fires with F
#   (screens change per input), and a door changes the room (screen changes
#   by a room-sized margin). The task's "d+s-hold" door premise is refuted:
#   room 7's right door is locked (room7_misc = ROOM_LOCK_R, no key in the
#   room) and there is no down door (room7_d = -1) — the up door (a then w)
#   is the empirically-verified room changer (m10-conflict ruling).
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

# 1. the title's logo band matches title.gif exactly: rows 20-43, 0
#   differing pixels. The CXNN noise bands (rows 0-13 and 52-63) are
#   excluded — the ROM decorates them with random noise, so the exact
#   full-frame premise is unsatisfiable (measured 2026-12-14: 1705/8192
#   pixels differ full-frame, every differing row in 0-13 or 52-63; the
#   logo band matches at 0, 955==955 lit cells). Both images are 128x64
#   (no downscale); img.py is imported, not executed (not executable).
err=$("$BIN" --headless --frames 30 --screenshot "$DIR/title.ppm" "$ROM" 2>&1) ||
    fail "title run failed ($err) — --keys support is M4 work"
dims=$(head -c 20 "$DIR/title.ppm" | sed -n '2p')
[ "$dims" = "128 64" ] || fail "title screen dimensions '$dims', want 128 64 (hires)"
out=$(python3 - "$DIR/title.ppm" "$REF" "$root/checks" <<'PYEOF' 2>&1
import sys
sys.path.insert(0, sys.argv[3])
import img
a = img._binarize(img.load(sys.argv[1]))
b = img._binarize(img.load(sys.argv[2]))
n = sum(1 for y in range(20, 44) for x in range(len(a[0])) if a[y][x] != b[y][x])
print("checks/m10.sh: title band rows 20-43: %d/%d pixels differ" % (n, 24 * len(a[0])))
sys.exit(0 if n == 0 else 1)
PYEOF
) || fail "title logo band does not match title.gif ($out)"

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

# 3. rooms change at the doors: the up door (zone x 50-60, y < 2) leads to
#   room 6. Reached by walking left into the zone, then holding w. The
#   "d+s-hold" premise is refuted (room 7's right door is locked —
#   room7_misc = ROOM_LOCK_R, no key in the room; no down door — room7_d =
#   -1; measured 2026-12-14: every d+s variant keeps the room-7 screen,
#   10-88 px diffs). Gate: the room-6 screen differs from the walk-right
#   screen by >= 100 px (measured 341, deterministic across runs — a room
#   change is a screen-sized change, not a same-room flicker).
printf '10 w press\n16 w release\n30 a press\n38 a release\n40 w press\n60 w release\n' > "$DIR/door.keys"
err=$("$BIN" --headless --frames 120 --keys "$DIR/door.keys" --screenshot "$DIR/door.ppm" "$ROM" 2>&1) ||
    fail "door run failed ($err)"
n=$(python3 - "$DIR/door.ppm" "$DIR/right.ppm" "$root/checks" <<'PYEOF' 2>&1
import sys
sys.path.insert(0, sys.argv[3])
import img
a = img._binarize(img.load(sys.argv[1]))
b = img._binarize(img.load(sys.argv[2]))
print(sum(1 for y in range(len(a)) for x in range(len(a[0])) if a[y][x] != b[y][x]))
PYEOF
) || fail "door diff failed ($n)"
[ "$n" -ge 100 ] || fail "the door never changed the room (screen differs by only $n px)"

exit 0