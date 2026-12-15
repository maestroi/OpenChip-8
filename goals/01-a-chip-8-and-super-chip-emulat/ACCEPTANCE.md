# ACCEPTANCE — qwenchip-8: CHIP-8 / SUPER-CHIP terminal emulator
Written 2026-12-13 from GOAL.md, REFERENCES.md, roms/LICENSES.md and ls/xxd of roms/. Tags: [known]=verified in repo, [from memory]=general knowledge, [unsure]=cannot tell.

## 1. What the target is
- `chip8-cli` [known]: the program to build — cargo workspace `chip8-core` (no I/O) + `chip8-cli`; no Rust source exists in the repo yet (root holds only docs, roms/, checks/__pycache__, target/) [known]. TUI: no-args opens a full-screen ROM list, arrows+Enter play, Esc back, q quits [known: GOAL.md].
- roms/br8kout.ch8 (199 B) [known]: Br8kout, a Breakout clone (SharpenedSpoon, chip8Archive, CC0 [known: LICENSES.md]); paddle slides, ball bounces, bricks vanish, score changes [known: GOAL.md].
- roms/danm8ku.ch8 (1319 B) [known]: Danm8ku (buffi), bullet-hell; title → key to start → WASD ship, 8 bullet waves, waits for a key after a hit [known: GOAL.md].
- roms/supersquare.ch8 (1569 B) [known]: Super Square (tann), SUPER-CHIP hires; W starts, A/D steer around closing walls, crash shows score, W restarts [known: GOAL.md].
- roms/binding.ch8 (3552 B) [known]: The Binding of COSMAC (buffi), SUPER-CHIP; WASD move, F fires, 42 screens over three floors with a boss, game-over menu [known: GOAL.md].
- roms/1-chip8-logo…8-scrolling.ch8 [known]: Timendus chip8-test-suite (GPL-3.0 [known: LICENSES.md]): CHIP-8 logo, IBM logo, corax+ (graphics), flags (VF/arith flags), quirks (per-platform behaviour, menu 1/2), keypad (key lighting), beep (sound timer), scrolling (SCHIP scroll); per-ROM checks also in GOAL.md line 16 [known].
- Conventions [known: GOAL.md]: keypad 1234/QWER/ASDF/ZXCV = hex 123C/456D/789E/A0BF everywhere; timers 60 Hz; headless mode `chip8-cli --headless --frames N --screenshot out.ppm [--keys keys.txt] [--platform chip8|schip] ROM`, PPM is 64x32 or 128x64.

## 2. Milestones (each adds one runnable/visible thing; none needs the whole product)
M1: `cargo build` produces chip8-cli; `chip8-cli --help` prints the key map; `chip8-cli roms/nope.ch8; echo $?` prints one error line and exits 1; `chip8-cli --headless --frames 1 --screenshot o.ppm roms/br8kout.ch8` writes a PPM of 64x32 pixels (check dims in header; exact PPM magic [unsure]).
M2: 2-ibm-logo draws the IBM logo: `--headless --frames 60 --screenshot ibm.ppm roms/2-ibm-logo.ch8`; compare with REFERENCES.md ibm-logo.png — block letters "IBM" on black [from memory for the look].
M3: 3-corax+ and 4-flags reach their pass screens (all checkmarks), same headless command; compare corax+.png, flags.png [known: GOAL.md line 16].
M4: keyboard works: a `--keys` script makes each of the 16 keys light in 6-keypad.ch8 with the GOAL layout; 7-beep shows a beep marker in the TUI status line while the sound timer runs [known: GOAL.md; marker is TUI-only, headless proof for beep [unsure]].
M5: 5-quirks passes both ways: `--platform chip8` (menu 1) and `--platform schip` modern (menu 2) with every line checked; compare quirks.png [known: GOAL.md].
M6: 8-scrolling passes as SUPER-CHIP lores modern and hires: every arrow inside its box; compare lores-scrolling.png [known: GOAL.md].
M7: Br8kout plays in the TUI: `chip8-cli roms/br8kout.ch8`; paddle slides with A/D, ball bounces, bricks disappear, score changes, right speed (7 inst/frame [known]); Esc → list, q → shell left clean [known: GOAL.md].
M8: Danm8ku plays: title shows, a key starts it, WASD ship dodges bullet waves, key-wait after a hit [known: GOAL.md].
M9: Super Square plays in hires: title and rules show, W starts, A/D steer the closing walls, crash shows score, W restarts; screen matches square.png [known: GOAL.md; image is a remote URL only].
M10: Binding of COSMAC plays: title matches title.gif, WASD walk, F fires, rooms change at doors, game over W/S picks and F confirms [known: GOAL.md].
M11: TUI complete: full-screen ROM list (title, platform, how-to line), half-block rendering at 64x16 / 128x32 plus status line, "terminal too small" message, mid-run resolution switch redrawn, Esc/q restore the terminal exactly (cursor visible, echo on) [known: GOAL.md].
M12: "Done means" [known: GOAL.md]: CI (build, tests, clippy, fmt) on push/PR; release workflow on a v* tag publishing a linux x86_64 binary with the CHANGELOG section as notes; README with install, how to play, key map, platform choice.

## 3. Ground truth outside the code
- Pass screens and reference images: suite-README, quirks.png, lores-scrolling.png, ibm-logo.png, corax+.png, flags.png, square.png, title.gif — GitHub URLs listed in REFERENCES.md only; no local copies exist (roms/ holds just the .ch8 files and LICENSES.md) [known].
- programs.json (per-game options/tickrate) and the .8o sources (danm8ku, supersquare, binding, 5-quirks): URLs in REFERENCES.md, not in the repo [known]; so per-game quirk flags cannot be cross-checked offline [known].
- SUPER-CHIP opcode reference: Octo's SuperChip.md, URL in REFERENCES.md [known]. ROM provenance/licences: roms/LICENSES.md [known].
- Byte sizes and first-16-byte headers of all 11 ROMs verified via ls + xxd [known]; e.g. supersquare.ch8 begins `18 17 06 00 ff ff…` — whether that is a valid entry point [unsure].