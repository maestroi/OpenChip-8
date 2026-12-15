# TOOLS.md

Repo state: docs + ROMs only so far (GOAL.md, REFERENCES.md, roms/, .gitignore). No Rust
code exists yet — the first increment creates the cargo workspace. verify.sh bootstraps
cleanly over that state.

## Language / stack (per GOAL.md constraints)
- Rust, cargo workspace: `chip8-core` (emulation, no I/O) + `chip8-cli` (terminal UI +
  headless mode). No `unsafe`. No emulation crates. Terminal handling may use one small
  crate (e.g. crossterm) or std only.
- ROMs in `roms/` are test inputs (Timendus suite + chip8Archive games); provenance in
  `roms/LICENSES.md`. They are NOT inputs to verify.sh.

## Toolchain (installed, verified)
- rustc 1.100.1 (stable, edition 2024 supported), cargo 1.100.1
- clippy 0.1.100 (`cargo clippy` works)
- rustfmt 1.11.0 (`cargo fmt` works)

## Commands
- Build: `cargo build --workspace`
- Test: `cargo test --workspace` (test runner: cargo test, unit/integration in-crate)
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Format check: `cargo fmt --all -- --check` (fix: `cargo fmt --all`)
- Gate: `./verify.sh` — runs fmt check, clippy (deny warnings), and tests; exits non-zero
  on failure. If Cargo.toml is absent (empty repo) it prints a note and exits 0.

## Gotchas
- First build may fetch deps from crates.io (e.g. crossterm); needs network once.
- GOAL.md "Done means" wants CI (build/tests/clippy/fmt) and a release workflow on `v*`
  tags matching the Cargo.toml version — keep verify.sh aligned with those steps.
- Never commit build output: `target/`, `__pycache__/`, `*.pyc` are gitignored. A stale
  `target/` dir and `checks/__pycache__` leftovers from earlier branches exist in the
  worktree; leave them out of git.
- `openloop.log` is a loop artifact, not build input.
- Headless CLI (`chip8-cli --headless ...`) and ROM pass screens are GOAL acceptance
  checks — they belong to plan items, not verify.sh.
- Keypad convention (COSMAC VIP map, hex 1..F) is fixed by GOAL.md; tests encoding keys
  must use it.

<!-- openloop:loop-tools -->
## OpenLoop's helpers (kept by the loop; do not edit this block)

- `/home/openloop/.local/bin/openloop play [--size 100x40] -- CMD ... < SCRIPT`: drives a terminal UI like a person (wait/expect text, type, key, screen FILE, ended); exits 0 when every step passes, else prints the failing step and the screen. Use it instead of hand-written tmux send-keys/sleep/capture-pane, also inside checks.
- `/home/openloop/.local/bin/openloop look SHOT [--before EARLIER] [--ref REFERENCE] -o OUT.png`: a screenshot side by side with an earlier one or a reference, changes in red, with a printed list of shapes and how far it agrees with the reference.
- `/home/openloop/.local/bin/openloop firstdiff A B [context-lines]`: the first line where two logs or traces differ, with context.
- `/home/openloop/.local/bin/openloop gate`: runs every acceptance check (CHECKS.md and each finished item's check) and lists each that fails; slow, so run it once in the background.
<!-- /openloop:loop-tools -->
