# TRY-IT — check this goal (XO-CHIP) yourself

A guide for a person who wants to verify GOAL.md — the XO-CHIP extension to
`chip8-cli` — with their own hands. Every command below was run by the writer
on this tree; the quoted outputs are the real ones. TUI colour counts come from
raw pty captures (tmux `pipe-pane`); screenshot evidence lives in
`.git/openloop-evidence/`.

## What to install or build

You need a Rust toolchain (stable `cargo`), `python3` (stdlib only), and
`tmux` for the TUI steps (any terminal ≥ 100 columns works instead — replace
the tmux commands with plain typing).

    cargo build --release

The binary lands in `target/release/chip8-cli` (or `cargo install --path
chip8-cli`, or the release binary per README.md — then use your installed
`chip8-cli` in place of `./target/release/chip8-cli`). All commands assume the
repository root, where `roms/` and `checks/` live.

## Steps

### 1. The options and keypad map (`--help`)

    ./target/release/chip8-cli --help

You should see the usage block with the XO-CHIP additions —
`--platform NAME   chip8 | schip | xochip (default: per-ROM profile)` and
`--wav PATH   write the buzzer's output as a 16-bit mono WAV` — plus the COSMAC
keypad map:

        = hex  1 2 3 C
               4 5 6 D
               7 8 9 E
               A 0 B F

### 2. A missing file is one error line, exit code 1 — never a panic

    ./target/release/chip8-cli roms/nope.ch8 ; echo $?

    error: rom not found: roms/nope.ch8
    1

### 3. No arguments: the ROM list — the four old games plus the two XO-CHIP games

    tmux new-session -d -s list -x 100 -y 40 './target/release/chip8-cli'
    sleep 1.5 && tmux capture-pane -p -t list

Verified output (tmux 100x40):

      qwenchip-8 — CHIP-8 / SUPER-CHIP ROM list

        > Br8kout                  CHIP-8      A/D paddle
          Danm8ku                  CHIP-8      W/A/S/D ship
          Super Square             SUPER-CHIP  W/A/D steer
          The Binding of COSMAC    SUPER-CHIP  W/A/S/D move, F fire
          Chicken Scratch          XO-CHIP     E/6 start, WASD move
          Skyward                  XO-CHIP     press 1 to start, WASD move

Down/Enter start a game; `q` quits the session (`tmux kill-session -t list`).

### 4. Headless proof commands (GOAL "Success looks like" 6)

    ./target/release/chip8-cli --headless --frames 60 --screenshot /tmp/ibm.ppm roms/2-ibm-logo.ch8
    head -c 20 /tmp/ibm.ppm | sed -n 2p
    python3 checks/img.py /tmp/ibm.ppm checks/expected/ibm-logo.png 0

    64 32
    checks/img.py: 0/2048 pixels differ

`--screenshot` writes the frame as a P6 PPM in the colours a person sees
(64x32 lores, 128x64 hires), `--keys` scripts key presses, `--platform xochip`
forces the XO-CHIP platform, `--wav` records the buzzer (step 10). Every
outcome below has such a command — no terminal needed.

### 5. Nothing breaks: the four old games and every old check still pass (GOAL 1)

    for n in $(seq 1 12); do sh -c "./checks/m$n.sh" >/dev/null 2>&1 && echo "m$n: PASS" || echo "m$n: FAIL"; done
    sh -c './checks/t1.sh'

Verified output — all twelve previous-goal gates plus the TUI speed gate:

    m1: PASS  ...  m12: PASS
    checks/t1.sh: t1 met: captures match GOAL-rate frames 100 -> 160 (diffs 0/0), rate 1.00x >= 0.9

Br8kout, Danm8ku, Super Square and The Binding of COSMAC play as today in the
TUI (status lines `br8kout.ch8  |  A/D paddle ...`, etc.); the CHIP-8/SUPER-CHIP
test ROMs still show their pass screens (m1–m12 above).

### 6. Test ROM 5-quirks passes as XO-CHIP: every line checked (GOAL 2)

Menu option `3` (XO-CHIP), held long enough for the menu's release wait:

    printf '10 3 press\n100 3 release\n' > /tmp/qxo.keys
    ./target/release/chip8-cli --headless --frames 7200 --platform xochip --keys /tmp/qxo.keys --screenshot /tmp/qxo.ppm roms/5-quirks.ch8
    sh -c './checks/xo2.sh'

    checks/xo2.sh: checkmark-column diffs (x12): 0
    (exit 0)

The gated assertion is the checkmark column at reference resolution (the value
column is platform-dependent by design; the full compare prints
`checks/img.py: 54/2048 pixels differ` for information only).

### 7. Test ROM 8-scrolling passes as XO-CHIP lores and hires (GOAL 2)

Nested menu: `2` (XO-CHIP platform) then `1` (lores) / `2` (hires):

    printf '10 2 press\n100 2 release\n120 1 press\n210 1 release\n' > /tmp/sl.keys
    ./target/release/chip8-cli --headless --frames 3600 --platform xochip --keys /tmp/sl.keys --screenshot /tmp/sl.ppm roms/8-scrolling.ch8
    python3 checks/img.py /tmp/sl.ppm checks/expected/lores-scrolling-xo.png 64

    64 32
    checks/img.py: 0/2048 pixels differ

    printf '10 2 press\n100 2 release\n120 2 press\n210 2 release\n' > /tmp/sh.keys
    ./target/release/chip8-cli --headless --frames 3600 --platform xochip --keys /tmp/sh.keys --screenshot /tmp/sh.ppm roms/8-scrolling.ch8
    python3 checks/img.py /tmp/sh.ppm checks/expected/hires-scrolling-xo.png 64

    128 64
    checks/img.py: 0/8192 pixels differ

Every arrow is inside its box on both resolutions. The gate
`sh -c './checks/xo3.sh'` exits 0 on the same legs (the *-xo.png references
were validated against the independent simulator `checks/xo3_ref.py` before
being recorded).

### 8. Chicken Scratch plays in colour (GOAL 3)

    tmux new-session -d -s cs -x 100 -y 40 './target/release/chip8-cli roms/chickenScratch.ch8'
    tmux pipe-pane -t cs -o 'cat >> /tmp/cs-raw.txt'
    sleep 2 && tmux capture-pane -p -t cs | tail -1

    chickenScratch.ch8  |  E/6 start, WASD move  |  P pause  Esc back/quit

Press `e` (hex 6 = the ROM's start key): the maze appears and the status line
gains `|  ♪ beep` (the sound marker, GOAL 5). Tap `w a s d`: the capture
changes (measured: 28 pane rows differ). The raw capture carries the game's
palette as 24-bit colour — `ESC[38;2;213;160;140` (pink background #D5A08C)
27752×, `ESC[38;2;124;67;0` (brown #7C4300) 18568×, `ESC[38;2;253;129;0`
(orange chicken #FD8100) 50×. Headless proof — the title is 128x64 on the card
palette and `e`/`5 7 8 9` start and move the chicken:

    sh -c './checks/xo4.sh'

    checks/xo4.sh: colours: ['#7C4300', '#D5A08c']
    (exit 0)

`title-card.png` is a 128x96 promo card, not a screen, so the gate compares it
for information only (layout); the gated legs are dims, palette, start and
response. `tmux send-keys -t cs q` quits the game.

### 9. Skyward plays in colour (GOAL 4)

    tmux new-session -d -s sw -x 100 -y 40 './target/release/chip8-cli roms/skyward.ch8'
    tmux pipe-pane -t sw -o 'cat >> /tmp/sw-raw.txt'
    sleep 2 && tmux capture-pane -p -t sw | tail -1

    skyward.ch8  |  press 1 to start, WASD move  |  P pause  Esc back/quit

Press `1`: the game starts. `a`/`d` move Amy, `w` jumps (again in mid-air for
a double jump), `s` throws a spear. The raw capture carries the game palette:
`ESC[38;2;75;99;111` (#4B636F) 32756×, `ESC[38;2;18;18;18` (#121212) 28041×,
`ESC[38;2;175;45;61` (#AF2D3D) 2379×. Headless proof:

    sh -c './checks/xo5.sh'

    checks/xo5.sh: colours: ['#121212', '#4B636f', '#AF2D3d']
    (exit 0)

`skyward.png` is a 634x315 promo screenshot, not a screen — layout reference
only, as in the gate. Hires needs ≥ 64 columns (the half-block picture is
64 wide); at ≥ 128 columns it draws 1:1. `tmux send-keys -t sw q` quits.

### 10. XO-CHIP sound is right: the spec example measures 1756 Hz (GOAL 5)

The spec's example — pattern `00 00 FF FF` ×4 at `pitch` 247 — plays at
4000·2^((247−64)/48) = 56200.06 Hz samples/s; the 16-byte buffer is 128
one-bit samples with a 32-sample period, so the tone is 56200.06/32 =
1756.25 Hz. No shipped ROM plays it, so the gate assembles the spec's bytes as
a test vector, runs `--wav` headless and measures zero crossings:

    sh -c './checks/xo6.sh'

    checks/xo6.sh: 1756 Hz over 2.117 s of sound (7434 crossings, 56200 Hz rate)
    (exit 0 — within 1 % of 1756.25 Hz, 16-bit mono)

The same gate checks the TUI status line shows `♪` while the buzzer plays and
not after (you saw it in step 8). A hand run of `--wav` on a shipped ROM:

    ./target/release/chip8-cli --headless --frames 300 --wav /tmp/beep.wav roms/7-beep.ch8
    python3 -c "import wave; w=wave.open('/tmp/beep.wav'); print(w.getnchannels(), w.getsampwidth(), w.getframerate(), w.getnframes()/w.getframerate())"

    1 2 4000 2.6994...

16-bit mono, 4000 Hz (the default pitch 64 rate). No audio plays over SSH by
design — the status line marks sound, `--wav` records it.

### 11. How to quit

In a game press `Esc`: you return to the ROM list. In the list press `Esc` (or
`q`): the app quits and leaves the terminal exactly as it was. Measured:

    tmux new-session -d -s q -x 100 -y 40 './target/release/chip8-cli; echo Q-RC=$?; sleep 5'
    sleep 1.5 && tmux send-keys -t q q && sleep 1 && tmux capture-pane -p -t q | grep Q-RC

    Q-RC=0

The shell answers and `echo ok` prints `ok` on a clean prompt — cursor visible,
echo on, no alternate-screen garbage left behind.
