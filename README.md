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

Headless — no terminal needed, writes the final framebuffer as a P6 PPM:

    chip8-cli --headless --frames 60 --screenshot out.ppm roms/2-ibm-logo.ch8
