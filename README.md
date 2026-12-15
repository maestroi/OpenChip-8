# chip8-cli — a CHIP-8 / SUPER-CHIP terminal emulator

Play CHIP-8 and SUPER-CHIP games in your terminal, over SSH too. The picture is drawn
with unicode half-blocks; the keypad follows the COSMAC VIP map
(`1 2 3 4 / Q W E R / A S D F / Z X C V` = hex `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`).

## Install

### Option A — download a release binary (linux x86_64)

1. Open the [Releases page](https://github.com/maestroi/QwenChip-8/releases) and pick
   the newest release.
2. Download `chip8-cli-linux-x86_64`, make it executable and run it with a ROM:

       chmod +x chip8-cli-linux-x86_64
       ./chip8-cli-linux-x86_64 roms/br8kout.ch8

### Option B — build from source

You need a Rust toolchain (stable `rustc`/`cargo`, edition 2021). From a clone of this
repository:

    cargo build --release

The binary lands in `target/release/chip8-cli` (the workspace root's `target/`, not
`chip8-cli/target/`). Equivalently, `cargo install --path chip8-cli` installs it as
`chip8-cli` into `~/.cargo/bin`.

## Platforms and how to pick one

Two platforms, with the settings table of GOAL.md: **CHIP-8** (menu 1) and
**SUPER-CHIP** (menu 2, "modern" = all SUPER-CHIP quirks). The no-args TUI list
shows each ROM's platform (Br8kout/danm8ku are CHIP-8; Super Square/binding are
SUPER-CHIP) plus a one-line how-to-play; arrows + Enter play the ROM as its
listed platform, and a ROM that asks itself which platform to use (5-quirks)
takes the platform from the menu choice you make there. Direct and headless runs
pick with `--platform chip8` or `--platform schip` (a bad name is an error, never
ignored); without it, a ROM runs as its per-ROM profile, and unknown ROMs default
to CHIP-8 at 15 instructions per frame.

## Run

    chip8-cli roms/br8kout.ch8     # play in your terminal; Esc or q quits
    chip8-cli --help               # options and the keypad map

ROMs ship in `roms/` (provenance and licences in `roms/LICENSES.md`); a missing or
invalid file prints one error line and exits 1.

## XO-CHIP: the colour games

XO-CHIP is the colour extension of CHIP-8 this emulator also implements: 64 KB of
memory (16-bit `I`), a second colour plane, scroll-up, `FN01`/`FN75`/`FN85`/`F000`,
and a pattern-buffer buzzer. Pick it with `--platform xochip` on a direct or
headless run; the no-args TUI list shows the two XO-CHIP games with their
platform and how-to-play:

- **Chicken Scratch** (hires, 64x128 px): E/6 start, WASD move (VIP digits
  `5 7 8 9` also work). Colours: background `#D5A08C` (pinkish), fill `#7C4300`
  (brown), fill2/blend `#FD8100` (orange).
- **Skyward** (hires): press 1 to start; A/D move Amy, W jumps (W again in
  mid-air double-jumps), S throws a spear (up to 3 on screen). Colours:
  background `#121212`, fill `#4B636F`, fill2/blend `#AF2D3D`.

Colours: XO-CHIP games draw on two colour planes; the headless PPM and the
TUI's half-blocks are painted with the game's palette (background / fill /
fill2 / blend), so the picture you see is in colour, not grey.

Headless also takes `--wav PATH`, which writes the buzzer's pattern-buffer
output as a 16-bit mono WAV at the playback rate `4000·2^((pitch−64)/48)` Hz,
looping while the sound timer is above zero:

    chip8-cli --headless --frames 300 --wav beep.wav roms/7-beep.ch8

Headless — no terminal needed, writes the final framebuffer as a P6 PPM:

    chip8-cli --headless --frames 60 --screenshot out.ppm roms/2-ibm-logo.ch8
