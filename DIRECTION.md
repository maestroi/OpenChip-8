# DIRECTION

**Focus:** M1 walking skeleton — the repo still has zero Rust code (the 08:12 M1 increment session ended with nothing committed), so land the cargo workspace per ARCHITECTURE.md (chip8-core + chip8-cli) and commit it; proof is the full M1 `(check: ...)` command in PLAN.md passing end to end.

**Parked:** M2+ (checks/m*.sh, ROM pass screens, games) until the M1 check passes; no per-quirk settings or SUPER-CHIP work beyond skeleton defaults.

**Watch:** An increment session can end without committing — keep M1 landing as small committed steps; checks/__pycache__ is stale from a prior branch, ignore it.

**Rulings:**
- Repo was re-bootstrapped 2026-12-13 on branch openloop/2026-12-13-schip: no Rust code, no NOTES.md, no PLAN-archive.md; the old log's fix items belong to a prior branch not in this history — treat the codebase as nonexistent and start at M1.
- `./verify.sh` exit 0 with "no Cargo.toml yet" is the only ground truth passing now; recorded in CHECKS.md as the gate, not milestone evidence.
- Plan order stands: M1 (skeleton incl. thinnest TUI + headless PPM) is the MVP wiring; correctness M3–M6 stay after M1/M2 and game play M7+ after — no reordering or extra wiring increment needed.
- 2026-12-13 lead: M1 increment session announced at 08:12 committed zero code (tree clean on bootstrap commits); no new wiring or fix increment added — M1 itself is the wiring item and no check failed, so PLAN.md is unchanged and M1 stays the top unchecked item.
