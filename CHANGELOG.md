# Changelog

This project adheres to Semantic Versioning; the GitHub Release notes for a `v*` tag
come from the section of this file whose heading matches that tag's version
(`v0.1.0` -> `## 0.1.0`).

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
