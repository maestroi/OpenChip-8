# DIRECTION

**Focus:** M1 walking skeleton — create the cargo workspace (chip8-core + chip8-cli per ARCHITECTURE.md) so the M1 check in PLAN.md passes end to end: `cargo build`, `--help` key map, missing-file exit 1, headless 64x32 PPM of `roms/br8kout.ch8`, and the TUI smoke run; proof is the full M1 `(check: ...)` command.

**Parked:** M2+ (ROM pass screens, games, checks/m2–m12 scripts) until the M1 check passes; no per-quirk settings or SUPER-CHIP work beyond what the skeleton's defaults need.

**Watch:** Fresh bootstrap — no failure pattern yet. The 2026-12-11 log entries (6-keypad TUI fixes, PLAN-archive) are from a previous branch absent from this git history; do not resurrect them.

**Rulings:**
- Repo was re-bootstrapped 2026-12-13 on branch openloop/2026-12-13-schip: no Rust code, no NOTES.md, no PLAN-archive.md; the old log's fix items belong to a prior branch not in this history — treat the codebase as nonexistent and start at M1.
- `./verify.sh` exit 0 with "no Cargo.toml yet" is the only ground truth passing now; recorded in CHECKS.md as the gate, not milestone evidence.
- Plan order stands: M1 (skeleton incl. thinnest TUI + headless PPM) is the MVP wiring; correctness M3–M6 stay after M1/M2 and game play M7+ after — no reordering or extra wiring increment needed.
