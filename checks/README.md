# checks/ — the milestone acceptance harness

One script per ACCEPTANCE milestone: `m1.sh` … `m12.sh` (the first goal's
milestones), plus `xo1.sh` … `xo7.sh` (the XO-CHIP goal's M1–M7, below). Each
runs that milestone's acceptance check against the real product and exits 0
**exactly** when the milestone is met, so every later PLAN item's
`(check: ./checks/mN.sh)` is a real measured gate — progress is measured, not
claimed.

## Shared conventions (m1.sh–m12.sh)

- **POSIX sh only.** `#!/bin/sh` + executable bit; the loop runs checks via
  `sh -c` and `/bin/sh` is dash here — no bashisms, no arrays, no `[[ ]]`.
  ESC is `printf '\033'` (octal works in dash), never `printf '\x1b'`
  (dash prints the literal text — NOTES 2026-12-13).
- **Run from anywhere.** Each script `cd`s to the repo root itself
  (`dirname $0/..`), builds with `cargo build --workspace`, and drives the
  real binary (`target/debug/chip8-cli`) and the real `roms/` inputs — never
  a reimplementation, never hardcoded answers for specific inputs.
- **Expected screens cached here, from REFERENCES.md.** `checks/expected/`
  holds the reference screens named in REFERENCES.md (plain data, committed,
  named as in REFERENCES.md — e.g. `ibm-logo.png`, `flags.png`,
  `quirks.png`, `lores-scrolling.png`, `square.png`, `title.gif`). A
  milestone that accepts a picture compares its headless PPM / TUI capture
  against the cached reference. No golden may be recorded from our own output
  before it matches a reference (CHECKS.md weak-check rule). M1 has no
  reference screen — REFERENCES.md's pictures are M2+ — so `m1.sh` gates
  M1 behaviourally: build, `--help` keypad map, one error line + exit 1 on a
  missing ROM, a P6 64x32 PPM with full pixel data, and a TUI that quits on
  Esc/q leaving the terminal clean.
- **Terminal legs use tmux with an explicit size.** `script` without a tty
  gives a 0x0 pty here, which hides picture/drift failures (CHECKS.md); quit
  is proven by the app's exit, terminal cleanliness by echo being back on
  (typed text appears in `tmux capture-pane` — a raw terminal swallows it).
- **Nothing in checks/ tests PLAN.md or the loop's own files.** No script
  reads, greps or asserts on PLAN.md, GOAL.md, NOTES.md, MILESTONE-MET,
  openloop.log or any other loop artifact — checks test the product, never
  the loop. No check edits source, tests or verify.sh.
- **Failure is loud and specific.** One `checks/mN.sh: M<N> not met:
  <reason>` line on stderr, exit 1; a check that cannot measure (missing
  tool) fails too rather than skipping.

## XO-CHIP goal gates (xo1.sh–xo7.sh)

The XO-CHIP goal's milestones (ACCEPTANCE.md M1–M7) get their own gates, one
per milestone, built on every convention above and **red-first**: each exits 1
today with its one loud reason line and turns green exactly when its milestone
lands — the harness for unimplemented work is written before the work, so
every later item is measured from day one.

- `xo1.sh` — M1: `--platform xochip` accepted and running end to end (P6 64x32
  PPM, unknown ROM grey — every pixel greyscale, non-blank, at most the four
  documented palette colours), bad platform = one error line + exit 1,
  chip8/schip unchanged.
- `xo2.sh` — M2: 5-quirks menu option 3 with `--platform xochip`; the
  checkmark column must match `expected/quirks.png` (m5's x12 column gate,
  tolerance 8); m5's chip8/schip legs stay green as the last leg.
- `xo3.sh` — M3: 8-scrolling as XO-CHIP lores (menu 2 then 1 — the suite
  README's forced value `4`) and hires (menu 2 then 2 — forced value `5`;
  the 0x1FF force slot lies outside the ROM file's load range and the CLI has
  no memory-poke flag, so the graphical menu drives the same selections).
  Tolerance 64 differing pixels at PPM resolution against
  `expected/lores-scrolling-xo.png` / `expected/hires-scrolling-xo.png` —
  measured fail scale 254/2048 and 332/8192 (arrows outside their boxes on a
  non-XO platform), so the tolerance keeps a 4–5x margin below any real
  scrolling failure. The `-xo` references were re-recorded 2026-12-15 (M3):
  the suite publishes no XO scrolling picture, so the cached
  `lores-scrolling.png`/`hires-scrolling.png` are its SUPER-CHIP pass screens
  (m6's tolerance-0 gate keeps them); the new ones come from `xo3_ref.py`, an
  independent simulator first validated by reproducing the suite's published
  lores-scrolling.png at 0/2048, then rendering the ROM's XO routines (which
  match this build's output 0/2048 and 0/8192).
- `xo4.sh` — M4: Chicken Scratch listed as platform XO-CHIP in the ROM list
  (tmux leg) and playing in colour: title screen on the card palette, key 6
  start + keys 5 7 8 9 (programs.json howto) change the screen into the
  gameplay palette with bg + fill present. `title-card.png` is a 128x96 promo
  card, not a screen, so — like m9's `square.png` (230x136) — it is compared
  for information only; the gated legs are structural.
- `xo5.sh` — M5: Skyward (ROM missing until M5) same shape as xo4: start
  screen + key 1 / 7 9 5 play run, palette `#121212/#4B636F/#AF2D3D` with bg +
  fill present; `skyward.png` (634x315 promo) informational only.
- `xo6.sh` — M6: sound. `--wav` writes a 16-bit mono WAV; the spec example
  (pattern `00 00 FF FF` x4 at pitch 247 → 4000·2^(183/48)/32 = 1756.25 Hz)
  measures 1756.25 Hz ±1% by zero crossings — no shipped ROM plays that
  example (7-beep is SOS morse), so the gate assembles the spec's byte
  sequence as the test vector; the TUI status line shows ♪ while the buzzer
  plays and not after.
- `xo7.sh` — M7: release-ready. `./verify.sh` green; README documents the
  XO-CHIP platform, colours, both games and `--wav`; crate version 0.2.0 +
  CHANGELOG `## 0.2.0`. The `v*` tag is a person's act (DIRECTION.md ruling)
  — printed for information, never gated.

`expected/` gained, named as in REFERENCES.md and sha256-verified against the
live URLs on 2026-12-15: the screens `hires-scrolling.png`, `title-card.png`,
`skyward.png`, `gameplay.gif` and the reference data `XO-ChipSpecification.md`
(the audio-formula and encoding source for xo6) and `programs.json` (the
per-game options/keys/colours source for xo4/xo5). The cached copy of the
spec differs from the live URL only in line wrapping (verified by diff); the
URL-faithful copy is committed.
