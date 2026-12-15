# checks/ — the milestone acceptance harness

One script per ACCEPTANCE milestone: `m1.sh` … `m12.sh`. Each runs that
milestone's acceptance check against the real product and exits 0 **exactly**
when the milestone is met, so every later PLAN item's `(check: ./checks/mN.sh)`
is a real measured gate — progress is measured, not claimed.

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
