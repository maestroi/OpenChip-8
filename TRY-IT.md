# TRY-IT — check this goal yourself

A guide for a person who wants to verify the goal in GOAL.md with their own hands.
Every command below was run on this tree; the quoted outputs are the real ones.
Screenshot evidence for each step lives in `.git/openloop-evidence/` (named after its check).

## What to install or build

You need a Rust toolchain (stable `cargo`) and `python3` (stdlib only, no pip packages).
From a clone of this repository:

    cargo build --release

The binary lands in `target/release/chip8-cli`. (Alternatively `cargo install --path
chip8-cli`, or download the linux x86_64 release binary per README.md — then use your
installed `chip8-cli` in place of `./target/release/chip8-cli` below.) All commands
assume you are in the repository root, where `roms/` and `checks/` live.

## Steps

### 1. The keypad map and the options (`--help`)

    ./target/release/chip8-cli --help

You should see the usage block and the COSMAC keypad map:

        = hex  1 2 3 C
               4 5 6 D
               7 8 9 E
               A 0 B F

    Esc returns to the ROM list; Esc in the list (or q) quits the TUI.

### 2. A missing file is one error line, exit code 1 — never a panic

    ./target/release/chip8-cli roms/nope.ch8 ; echo $?

You should see:

    error: rom not found: roms/nope.ch8
    1

### 3. No arguments: the ROM list (arrow keys + Enter)

    ./target/release/chip8-cli

In a terminal at least 80 columns wide you should see the list (verified in a
tmux 100x40 pane):

    qwenchip-8 — CHIP-8 / SUPER-CHIP ROM list

      COSMAC keypad: 1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F

     > Br8kout                  CHIP-8      A/D paddle
       Danm8ku                  CHIP-8      W/A/S/D ship

Press Down to move the `>` and Enter to start a game. The list carries the four
games (Br8kout, Danm8ku, Super Square, binding); the test ROMs are verification
inputs — run them by filename, as in steps 6–9.

### 4. Headless runs (GOAL "Success looks like" 6) — no terminal needed

    ./target/release/chip8-cli --headless --frames 60 --screenshot /tmp/ibm.ppm roms/2-ibm-logo.ch8
    head -c 20 /tmp/ibm.ppm

The header must read `P6` then `64 32` (a 64x32 game is 64x32 pixels; a hires
game like supersquare.ch8 prints `128 64` instead). `--keys` scripts and
`--platform chip8|schip` drive menu ROMs headlessly — steps 7–8 use them.
Evidence: `.git/openloop-evidence/m1.ppm`, `m10-fx0a.txt`.

### 5. Test ROM 2-ibm-logo shows the IBM logo (GOAL 5)

    python3 checks/img.py /tmp/ibm.ppm checks/expected/ibm-logo.png 0

You should see exactly:

    checks/img.py: 0/2048 pixels differ

(the reference is the Timendus ibm-logo.png; evidence `.git/openloop-evidence/m2.ppm`, `m2.txt`).

### 6. Test ROMs 3-corax+ and 4-flags: all checkmarks (GOAL 5)

    ./target/release/chip8-cli --headless --frames 3600 --screenshot /tmp/corax.ppm roms/3-corax+.ch8
    python3 checks/img.py /tmp/corax.ppm checks/expected/corax+.png 0
    ./target/release/chip8-cli --headless --frames 3600 --screenshot /tmp/flags.ppm roms/4-flags.ch8
    python3 checks/img.py /tmp/flags.ppm checks/expected/flags.png 0

Both must print `checks/img.py: 0/2048 pixels differ` (evidence `.git/openloop-evidence/m3.txt`).
Test ROM 6-keypad (each key lights when pressed, same layout): `sh -c './checks/m4.sh'`
exits 0 (evidence `m4_exact_map.txt`, `m4-keys.txt`).

### 7. Test ROM 5-quirks: every line checked, both platforms (GOAL 5)

CHIP-8 leg (menu choice `1`):

    printf '10 1 press\n100 1 release\n' > /tmp/q8.keys
    ./target/release/chip8-cli --headless --frames 7200 --platform chip8 --keys /tmp/q8.keys --screenshot /tmp/q8.ppm roms/5-quirks.ch8
    python3 checks/img.py /tmp/q8.ppm checks/expected/quirks.png

You should see `checks/img.py: 0/2048 pixels differ`. SUPER-CHIP modern leg (menu
`2` then `1`): replace the keys file with
`printf '10 2 press\n110 2 release\n120 1 press\n230 1 release\n' > /tmp/q2.keys`
and the flags with `--platform schip --keys /tmp/q2.keys`. The full compare there
prints `88/2048 pixels differ` — the value column is platform-dependent by design
(GOAL's settings table); the gated assertion is the checkmark column, which both
legs pass: `sh -c './checks/m5.sh'` exits 0 with `checkmark-column diffs (x12): 0`
on both legs (evidence `.git/openloop-evidence/m5.txt`).

### 8. Test ROM 8-scrolling: every arrow inside its box (GOAL 5)

    printf '10 1 press\n100 1 release\n120 1 press\n210 1 release\n230 1 press\n320 1 release\n' > /tmp/scroll.keys
    ./target/release/chip8-cli --headless --frames 3600 --platform schip --keys /tmp/scroll.keys --screenshot /tmp/scroll.ppm roms/8-scrolling.ch8
    python3 checks/img.py /tmp/scroll.ppm checks/expected/lores-scrolling.png 0

You should see `checks/img.py: 0/2048 pixels differ` (SUPER-CHIP lores modern).
The hires leg (`128 64`, non-blank) is gated by `sh -c './checks/m6.sh'`, exit 0
(evidence `.git/openloop-evidence/m6.txt`).

### 9. Br8kout plays (GOAL 1): paddle, ball, bricks, score, right speed

In a terminal at least 100 columns wide:

    ./target/release/chip8-cli roms/br8kout.ch8

You should see the centred brick field with the ball and paddle, and the status
line (verified in tmux 100x40):

    br8kout.ch8  |  A/D paddle  |  P pause  Esc back/quit  |  score: 6

Press `d` five times: the paddle's bottom row slides right (measured start col
48 -> 52) and the score climbs as the ball XORs bricks away (measured `score: 126`
a second later; it can drop and reset to 0 on a ball loss — the ROM's own toggle
and CLS restart, disclosed in NOTES.md). Bricks break at a human pace (7
instructions per frame at 60 Hz), not a slideshow or blur. Evidence:
`.git/openloop-evidence/br8kout-score.txt`. `P` pauses (`| paused` in the status line).

### 10. Danm8ku plays (GOAL 2): title, key start, WASD, waves, key-wait

    ./target/release/chip8-cli roms/danm8ku.ch8

The title logo shows (16 picture rows in a tmux 100x40 capture), the status line
reads `danm8ku.ch8  |  W/A/S/D ship  |  P pause  Esc back/quit`. Press `5`
(hex 5 = the ROM's start key): the screen changes — the waves animate (verified:
captures before/after `5` differ). Move with `W A S D`. After a hit the game
waits for a key (its OUCH screen is a two-key wait, `FX0A; FX0A` in the ROM —
the second press returns to the title; evidence `.git/openloop-evidence/fxdan-ouch.txt`).

### 11. Super Square plays in hires (GOAL 3): title, W start, A/D steer, crash score, W restart

Needs a terminal at least 128 columns wide. In a 100-column pane you should
instead see:

    terminal too small: need 128x33 (128x64 picture in half-blocks + status line)

In a tmux 150x45 pane:

    ./target/release/chip8-cli roms/supersquare.ch8

The title shows the SUPER/SQUARE glyphs, the rules box and the ROM's side bars —
the same letter shapes as `square.png` (REFERENCES.md; that reference is a ~5x
mid-region crop, so the compare is structural — evidence `.git/openloop-evidence/fixsq.txt`).
Press `W`: about 4 s later the capture shows the clean square outline

    █    █

and the status line `supersquare.ch8  |  W/A/D steer  |  P pause  Esc back/quit  |  score: 0`.
Press `d`: the outline stays and the capture changes (steering acted; the exact
1-px dot move is pinned by `fixsq-steer-dot` in CHECKS.md). Leave it idle ~40 s:
the screen goes static (the crash) and the status line still reads `score: 0` —
the digit is there from the crash until W; the value itself reads 0 because the
ROM's score byte wraps at the first crash (disclosed in NOTES.md). Press `W`:
the game restarts (captures before/after W differ — verified). Evidence:
`.git/openloop-evidence/fixsq.txt`, `fixsq.tui.txt`.

### 12. The Binding of COSMAC plays in hires (GOAL 4): title, WASD, F, doors, game over

Needs a terminal at least 128 columns wide (100 columns: the same `terminal too
small: need 128x33` line). In a tmux 140x45 pane:

    ./target/release/chip8-cli roms/binding.ch8

The title shows (its text rows match `title.gif` exactly — diff 0 on the text
rows; the reference's noise bands are a non-reproducible capture, CHECKS.md
m10-conflict; evidence `.git/openloop-evidence/m10.txt`). The status line reads
`binding.ch8  |  W/A/S/D move, F fire  |  P pause  Esc back/quit`. Press `w`,
then `d` three times, then `f`: each changes the capture (verified: b1/b2/b3 all
differ from the title) — the player walks and fires. Rooms change at the doors
(headless proof `fixbind` in CHECKS.md). On game over, `W`/`S` pick between the
two restart options and `F` confirms (menu 226 lit px vs post-F 719 — the live
game-over is hard to reach in play; DIRECTION run-12 ruling).

### 13. How to quit

In a game press `Esc`: you return to the ROM list. In the list press `Esc` (or
`q`): the app quits and leaves the terminal exactly as it was — cursor visible,
echo on, prompt on a clean line. Verify with:

    echo ok

which should print `ok` on a clean prompt (verified repeatedly; evidence
`.git/openloop-evidence/m1.txt`, `m11.txt`). No flicker on the way out: a 4 s raw
capture of a br8kout session holds exactly one clear-screen sequence (entry only).
