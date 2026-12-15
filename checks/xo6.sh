#!/bin/sh
# checks/xo6.sh — milestone M6 acceptance check: pattern-buffer sound.
#   --wav out.wav must write a 16-bit mono WAV, and the spec example (XO-Chip
#   Specification.md audio section: pattern buffer 00 00 FF FF x4 at pitch 247,
#   playback rate 4000*2^((pitch-64)/48) Hz; the 16-byte pattern is 128 one-bit
#   samples whose 32-sample period gives 4000*2^(183/48)/32 = 1756.25 Hz) must
#   measure 1756.25 Hz +/-1% from the WAV by zero crossings. No shipped ROM
#   plays that example (roms/7-beep.ch8 is the suite's SOS-morse beep test),
#   so the gate assembles the spec's exact byte sequence as the test vector:
#     0x200: A280  I := 0x280        0x204: 60F7  V0 := 247
#     0x202: F002  audio := mem[I..] 0x206: F03A  pitch := V0
#     0x208: 607F  V0 := 127         0x20A: F018  st := V0 (~2.1 s of buzzer)
#     0x20C: 120C  loop              0x280: 00 00 FF FF (x4)
#   and the TUI status line must show the ♪ marker while the buzzer plays
#   (and not after it ends).
# Red-first: --wav is not an option yet (and XO-CHIP unimplemented), so this
# exits 1 today and turns green exactly when M6 lands.
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M6
# is met; on failure prints one "M6 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

BIN="$root/target/debug/chip8-cli"
S1=xo6-beep
DIR=$(mktemp -d "${TMPDIR:-/tmp}/checks-xo6-XXXXXX") || exit 1

cleanup() {
    tmux kill-session -t "$S1" 2>/dev/null || true
    rm -rf "$DIR"
}
trap cleanup EXIT HUP INT TERM

fail() {
    echo "checks/xo6.sh: M6 not met: $*" >&2
    exit 1
}

command -v cargo   >/dev/null 2>&1 || fail "cargo not installed"
command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
command -v tmux    >/dev/null 2>&1 || fail "tmux not installed"

cargo build --workspace >/dev/null 2>&1 || fail "cargo build --workspace failed"

# the spec example as a test vector (encodings per XO-ChipSpecification.md and
# chip8-core's 0x18 sound-timer store; pattern 00 00 FF FF x4 at 0x280).
python3 - "$DIR/spec-beep.ch8" <<'EOF'
import sys
code = bytes([
    0xA2, 0x80,   # I := 0x280
    0xF0, 0x02,   # audio: pattern buffer := mem[I..I+15]
    0x60, 0xF7,   # V0 := 247
    0xF0, 0x3A,   # pitch := V0
    0x60, 0x7F,   # V0 := 127
    0xF0, 0x18,   # st := V0 (127 frames ~ 2.1 s of buzzer; F018 is the
                  # sound timer — Octo `case 0x18: buzzTimer(st)`; F015 is
                  # the delay timer, which this ROM does not use)
    0x12, 0x0C,   # loop: JP 0x20C (self)
])
rom = bytearray(0x90)
rom[0:len(code)] = code
rom[0x80:0x90] = bytes([0x00, 0x00, 0xFF, 0xFF] * 4)
open(sys.argv[1], 'wb').write(bytes(rom))
EOF

# 1. --wav writes the WAV (16-bit mono measured below).
err=$("$BIN" --headless --frames 240 --platform xochip --wav "$DIR/out.wav" \
        "$DIR/spec-beep.ch8" 2>&1) ||
    fail "--wav run failed ($err)"
[ -f "$DIR/out.wav" ] || fail "--wav wrote no file"

# 2. the spec example measures 1756.25 Hz +/-1% from the WAV.
python3 - "$DIR/out.wav" <<'EOF' || fail "WAV is not the spec example's 1756.25 Hz tone (see line above)"
import struct
import sys
import wave
w = wave.open(sys.argv[1])
nch, sw, rate, nf = w.getnchannels(), w.getsampwidth(), w.getframerate(), w.getnframes()
if nch != 1:
    print("checks/xo6.sh: WAV has %d channels, want 1 (mono)" % nch)
    sys.exit(1)
if sw != 2:
    print("checks/xo6.sh: WAV sample width %d bytes, want 2 (16-bit)" % sw)
    sys.exit(1)
samples = struct.unpack('<%dh' % nf, w.readframes(nf))
if not samples:
    print("checks/xo6.sh: WAV is empty")
    sys.exit(1)
peak = max(max(samples), -min(samples))
if peak == 0:
    print("checks/xo6.sh: WAV is silent")
    sys.exit(1)
thr = peak // 2
on = [i for i, s in enumerate(samples) if abs(s) >= thr]
start, end = on[0], on[-1]
dur = (end - start + 1) / rate
cross = sum(1 for a, b in zip(samples[start:end], samples[start + 1:end + 1])
            if (a < 0) != (b < 0))
freq = cross / 2.0 / dur
print("checks/xo6.sh: %d Hz over %.3f s of sound (%d crossings, %d Hz rate)"
      % (round(freq), dur, cross, rate))
want = 1756.25
sys.exit(0 if abs(freq - want) <= 0.01 * want and dur >= 0.5 else 1)
EOF

# 3. the TUI status line shows ♪ while the buzzer plays (sound runs ~0.03 s
# to ~2.15 s; capture at 1.2 s is inside the window, at 4.0 s after it).
tmux kill-session -t "$S1" 2>/dev/null || true
tmux new-session -d -s "$S1" -x 100 -y 40 \
    "$BIN --platform xochip $DIR/spec-beep.ch8; echo APP-EXITED; sleep 60" ||
    fail "tmux new-session (beep) failed"
sleep 1.2
cap=$(tmux capture-pane -p -t "$S1" 2>/dev/null) || fail "capture beep"
case "$cap" in
    *APP-EXITED*) fail "the app exited before the buzzer window" ;;
esac
status=$(printf '%s\n' "$cap" | tail -n 1)
case "$status" in
    *♪*) ;;
    *) fail "status line shows no ♪ while the buzzer plays (got: $status)" ;;
esac
sleep 2.8
cap=$(tmux capture-pane -p -t "$S1" 2>/dev/null) || fail "capture beep after"
status=$(printf '%s\n' "$cap" | tail -n 1)
case "$status" in
    *♪*) fail "status line still shows ♪ after the buzzer ended (got: $status)" ;;
esac
tmux send-keys -t "$S1" q || fail "send-keys q"
sleep 0.5
tmux kill-session -t "$S1" 2>/dev/null || true

exit 0