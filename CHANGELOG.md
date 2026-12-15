# Changelog

This project adheres to Semantic Versioning; the GitHub Release notes for a `v*` tag
come from the section of this file whose heading matches that tag's version
(`v0.1.0` -> `## 0.1.0`).

## 0.2.0 - 2026-12-15

XO-CHIP — the colour extension of CHIP-8 — lands, with two colour games:

- XO-CHIP platform: 64 KB memory / 16-bit `I`, dual colour planes, scroll-up
  (`00CN`/`00FB`/`00FC`/`00DN`), `FN01` plane mask, `FN75`/`FN85` flag
  registers, `F000` wide `I`, pattern-buffer buzzer (`F002` copy, `FX3A`
  pitch, `F018` sound timer).
- Two XO-CHIP games in `roms/` and the TUI list: **Chicken Scratch** (E/6
  start, WASD move; brown/orange on pink) and **Skyward** (press 1 to start;
  A/D move, W double-jumps, S throws spears).
- `--platform xochip` for direct and headless runs, with per-ROM profiles
  (tickrate, quirks, colours) from GOAL.md/programs.json.
- `--wav PATH` (headless): the buzzer as a 16-bit mono WAV at
  `4000·2^((pitch−64)/48)` Hz.
- Colour TUI: games render in their palette's half-blocks; hires games play
  from a 64-column terminal.
- CI runs the XO-CHIP headless gates (`checks/xo1.sh` ... `checks/xo7.sh`) on
  every push and pull request, alongside fmt/clippy/tests.

## 0.1.0 - 2026-12-13

First release — the walking skeleton (milestone M1):

- Cargo workspace `chip8-core` (emulation, no I/O) + `chip8-cli` (terminal UI and
  headless mode).
- `chip8-cli roms/br8kout.ch8` plays in the terminal: framebuffer drawn in unicode
  half-blocks, Esc or q quits and leaves the terminal exactly as it was; a missing or
  invalid file gives one error line and exit 1.
- Headless mode: `chip8-cli --headless --frames N --screenshot out.ppm <rom.ch8>`
  writes the final framebuffer as a 64x32 (or 128x64) P6 PPM.
- `--help` prints the options and the COSMAC VIP keypad map.
- CI (fmt, clippy -D warnings, tests via `./verify.sh`) on every push and pull
  request; a `v*` tag builds the linux x86_64 binary and publishes it here with this
  section as the notes.
