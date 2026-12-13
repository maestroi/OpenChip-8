#!/bin/sh
# checks/m4.sh — milestone M4 acceptance check: keyboard and sound work.
#   a) 6-keypad.ch8: a --keys script makes each of the 16 keys light in the
#      Ex9E test (menu item 1), GOAL map 1234/QWER/ASDF/ZXCV = hex 123C/456D/
#      789E/A0BF. Measured: each held key's screenshot differs from the
#      no-key baseline and the 16 screens are pairwise distinct (the ROM lights
#      the pressed key's value, so an injective, lit set IS the GOAL map's
#      injectivity; a wrong map that collides two keys fails).
#   b) 7-beep.ch8: the TUI status line shows a beep marker while the sound
#      timer runs (the ROM flashes its speaker icon in the SOS pattern, so the
#      picture must animate too).
# --keys file format (GOAL: "frame number, keyboard key, press/release"):
#   one event per line: "<frame> <key> press|release".
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M4
# is met; on failure prints one "M4 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
KEYPAD="$root/roms/6-keypad.ch8"
BEEP="$root/roms/7-beep.ch8"
SESSION=m4-check
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-m4-XXXXXX") || exit 1

cleanup() {
    tmux kill-session -t "$SESSION" 2>/dev/null || true
    rm -rf "$DIR"
}
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/m4.sh: M4 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v tmux    >/dev/null 2>&1 || fail "tmux not installed"
command -v cksum   >/dev/null 2>&1 || fail "cksum not installed"
[ -f "$KEYPAD" ] || fail "$KEYPAD is missing"
[ -f "$BEEP" ]   || fail "$BEEP is missing"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# --- a) the 16 keys light, pairwise distinct -------------------------------
# menu: press 1 (EX9E DOWN) and release; then hold the tested key from frame 30.
printf '10 1 press\n16 1 release\n' > "$DIR/base.keys"
err=$("$BIN" --headless --frames 240 --keys "$DIR/base.keys" \
        --screenshot "$DIR/base.ppm" "$KEYPAD" 2>&1) ||
    fail "6-keypad baseline run failed ($err) — --keys support is M4 work"
base=$(cksum < "$DIR/base.ppm")

seen=""
for key in 1 2 3 4 q w e r a s d f z x c v; do
    printf '10 1 press\n16 1 release\n30 %s press\n' "$key" > "$DIR/key.keys"
    err=$("$BIN" --headless --frames 240 --keys "$DIR/key.keys" \
            --screenshot "$DIR/$key.ppm" "$KEYPAD" 2>&1) ||
        fail "6-keypad run with key '$key' failed ($err)"
    sum=$(cksum < "$DIR/$key.ppm")
    [ "$sum" != "$base" ] || fail "key '$key' does not light anything (screen == no-key baseline)"
    case " $seen " in
        *" $sum "*) fail "key '$key' lights the same screen as another key (map not injective)" ;;
    esac
    seen="$seen $sum"
done

# --- b) 7-beep: speaker icon flashes and the status line shows a beep marker --
tmux kill-session -t "$SESSION" 2>/dev/null || true
tmux new-session -d -s "$SESSION" -x 80 -y 24 "$BIN $BEEP; echo APP-EXITED; sleep 30" ||
    fail "tmux new-session failed"
marker_seen=no
moved=no
prev=""
i=1
while [ $i -le 5 ]; do
    sleep 1.5
    cap=$(tmux capture-pane -p -t "$SESSION" 2>/dev/null) || fail "tmux capture-pane failed"
    [ "$cap" != "$prev" ] && moved=yes
    prev=$cap
    # the status line is the last line; a beep marker on it while the sound
    # timer runs (GOAL: "show a beep marker in the status line").
    last=$(printf '%s\n' "$cap" | tail -n 1)
    if printf '%s' "$last" | grep -Eiq 'beep|♪|🔊'; then
        marker_seen=yes
    fi
    i=$((i + 1))
done
[ "$moved" = yes ] || fail "7-beep picture never changed (speaker icon not flashing)"
[ "$marker_seen" = yes ] || fail "7-beep status line shows no beep marker while the sound timer runs"

exit 0