# Goal
A CHIP-8 and SUPER-CHIP emulator in Rust that a person plays in their terminal, over SSH: they run `chip8-cli`, pick a game from a list and play it with the keyboard, and every game runs with the settings it was written for.

## How a person uses it
- `chip8-cli` with no arguments opens a full-screen terminal UI listing the ROMs in `roms/` (title, platform and one line on how to play); arrow keys + Enter start one. `chip8-cli roms/br8kout.ch8` starts a game directly.
- The game fills the terminal, centred, nothing left of the shell's old text, drawn with unicode half-blocks (two pixels per cell): 64x32 games take 64 columns x 16 rows, 128x64 (SUPER-CHIP hires) games take 128 columns x 32 rows, plus one status line. A game that switches resolution mid-run is redrawn at the new size. If the terminal is too small for the current resolution, the screen says which size is needed instead of drawing a cut-off picture.
- The status line shows the game's keys and `P pause  Esc back/quit`.
- Esc returns to the list; Esc in the list (or `q`) quits and leaves the terminal exactly as it was (cursor visible, echo on, prompt on a clean line).
- A missing or invalid file gives a one-line error and exit code 1, never a panic.

## Success looks like
1. Br8kout plays: the paddle slides with A and D, the ball bounces, bricks disappear when hit, the score changes; at the right speed (not a slideshow, not a blur).
2. Danm8ku plays: its title shows, a key starts it, the ship moves with W A S D and the bullet waves come; after a hit it waits for a key.
3. Super Square plays in hires: title and rules show, W starts it, A and D steer around the closing walls, a crash shows the score and W restarts. The screen matches `square.png` (REFERENCES.md).
4. The Binding of COSMAC plays in hires: its title matches `title.gif`, the player walks with W A S D and fires with F, rooms change at the doors; on game over W and S pick an option and F confirms.
5. The test ROMs show their documented pass screens: 2-ibm-logo (the IBM logo), 3-corax+ and 4-flags (all checkmarks), 6-keypad (each key lights when pressed, same keyboard layout), 5-quirks with every line checked both when the person picks `1` (CHIP-8) and when they pick `2` then modern (SUPER-CHIP), and 8-scrolling with every arrow inside its box for SUPER-CHIP lores modern and SUPER-CHIP hires (`lores-scrolling.png`).
6. Headless runs for checks: `chip8-cli --headless --frames N --screenshot out.ppm [--keys keys.txt] [--platform chip8|schip] ROM` (keys.txt: frame number, keyboard key, press/release; the PPM is the current resolution, 64x32 or 128x64), so every outcome above also has a command that proves it without a terminal.

## Facts about the target
- Keypad layout (CHIP-8 convention, COSMAC VIP): keyboard `1 2 3 4 / Q W E R / A S D F / Z X C V` = hex `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`, lower and upper case. Every ROM uses this one map; no per-game aliases, no digit-key mapping.
- SUPER-CHIP instructions (Octo's SuperChip.md): `00FF` hires 128x64, `00FE` back to 64x32, `00CN` scroll down N pixels, `00FB`/`00FC` scroll right/left 4 pixels, `DXY0` draws a 16x16 sprite (32 bytes, two per row), `FX30` points I at a big (8x10) hex digit, `FX75`/`FX85` save/restore V0..VX to 8 flag registers, `00FD` exits. The exact scroll distances in lores are what 8-scrolling checks.
- Settings differ per platform. Each behaviour below is what 5-quirks.ch8 (its source, 5-quirks.8o) expects:

  | Behaviour | CHIP-8 (`1`) | SUPER-CHIP modern (`2`) |
  |---|---|---|
  | `8XY1`/`8XY2`/`8XY3` (OR/AND/XOR) | set VF to 0 | leave VF alone |
  | `FX55`/`FX65` | I ends at I+X+1 | I unchanged |
  | Drawing a sprite | waits for the next 60 Hz frame (at most 60 sprites a second) | no wait |
  | Sprite at the screen edge | clipped (the start position wraps: x mod width, y mod height) | clipped, in lores and hires |
  | `8XY6`/`8XYE` | shift VY, result into VX | shift VX in place |
  | `BNNN` | jump to NNN + V0 | jump to XNN + VX |

- Games from the chip8Archive are written for Octo and carry their own settings in `programs.json` (`options`), which the shipped ROMs must use: OR/AND/XOR leave VF alone, sprites never wait for the frame, and per game: `shiftQuirks: false` = shift VY into VX, `loadStoreQuirks: false` = FX55/FX65 end with I at I+X+1, `clipQuirks: false` = sprites wrap around the edges (true = clipped), `jumpQuirks: false` = BNNN jumps to NNN + V0.
- Br8kout (SharpenedSpoon): "Keys 7 and 9 slide the paddle" = keyboard A and D. 7 instructions per frame. shift VY, I advances, wrap.
- Danm8ku (buffi): "Survive 8 waves of exciting bullet patterns". No shooting. Keys hex 5 7 8 9 = W A S D (source: `posttitle` and the movement checks in danm8ku.8o). Waits for a key on the title and after a hit. 1000 instructions per frame. shift VY, I advances, wrap. Plain CHIP-8 opcodes. It needs these settings: with "I unchanged" its title logo is not drawn.
- Super Square (tann, SUPER-CHIP): "Key 5 starts it. Keys 7 and 9 are your only controls" = W starts, A and D steer; after a crash W restarts (`restartLoop` in supersquare.8o). Switches to hires at start. 500 instructions per frame. shift VY, I advances, wrap.
- The Binding of COSMAC (buffi, SUPER-CHIP): "Keys 5 7 8 9 move you around the room, key E fires" = W A S D move, F fires (binding.8o: `KEY_F 0x0E`). Hires. 42 screens across three floors with a boss at the end. Game over screen: W/S choose between two restart options, F confirms. 1000 instructions per frame. shift VY, I advances, clipped at the edges.
- Test ROMs run as their platform: 1-4, 6, 7 as CHIP-8; 5-quirks asks which platform and must pass for the one picked (the emulator takes the platform from the menu choice the person makes, or from `--platform`); 8-scrolling as SUPER-CHIP. Unknown ROMs default to CHIP-8 at 15 instructions per frame; `--platform` and `--speed N` override.
- Timers (delay, sound) tick at 60 Hz; the screen is drawn once per 60 Hz frame.
- Test ROM pass screens and what each checks: the Timendus chip8-test-suite README (see REFERENCES.md); compare with its pictures.

## Conventions
- The keypad layout above, everywhere: TUI, --keys files, --help, README.
- Terminals over SSH and inside tmux send key presses and auto-repeats but no key releases. A key counts as held while its presses/repeats keep arriving and as released about 150 ms after the last one (or at once when the terminal does report a release); FX0A finishes on that release. A game never sees a key stuck down.
- Sound: track the sound timer; show a beep marker in the status line (no audio output).

## Done means
- CI on push and pull request (build, tests, clippy, fmt).
- A release workflow: pushing a `v*` tag builds the linux x86_64 binary and publishes it as a GitHub Release with the CHANGELOG section as notes; the tag matches the Cargo.toml version.
- README: install (Releases download or `cargo install --path chip8-cli`), how to play, the key map, the platforms and how to pick one.

## Non-goals
Cycle accuracy, legacy (HP48) SUPER-CHIP behaviour, XO-CHIP, audio output, colours, a GUI window, a debugger.

## Constraints
- Rust, cargo workspace: `chip8-core` (no I/O) + `chip8-cli`. No unsafe. No emulation crates; terminal handling may use one small crate (e.g. crossterm) or std only.
- ROMs: only the freely licensed ones in `roms/`; provenance in roms/LICENSES.md.
- Never commit build output or binaries.
