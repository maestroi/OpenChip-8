# DIRECTION

**Focus:** the one thing the next session must do — fix the TUI render drift in chip8-cli/src/tui.rs (render() writes each row with a bare '\n', no '\r'; picture rows start at arbitrary columns) and land the top `- [ ] fix:` item in PLAN.md: its full `(check: ...)` command (build, help, missing-file, P6 64x32 PPM, script quit, plus the 100x40 tmux capture assertion: >= 16 picture rows, all starts <= 8, q ends the session) must exit 0.

**Parked:** M1 proper and everything below it (checks/m*.sh harness, CI/release, M2 ibm-logo compare, quirks/SUPER-CHIP, games) until the fix item passes; no new features, no refactors beyond render()'s row-start handling.

**Watch:** Green checks + weak assertions let QA reopen M1 — the TUI leg passed on exit 0 while the picture was garbled; the strengthened check was verified to fail on the buggy build before being written into the plan (LESSONS: make sure a check can fail). Also: an increment session can die mid-attempt uncommitted (08:36 leftovers discarded) — commit the fix as one small step.

**Rulings:**
- Repo was re-bootstrapped 2026-12-13 on branch openloop/2026-12-13-schip: no Rust code, no NOTES.md, no PLAN-archive.md; the old log's fix items belong to a prior branch not in this history — treat the codebase as nonexistent and start at M1.
- Plan order stands: M1 (skeleton incl. thinnest TUI + headless PPM) is the MVP wiring; correctness M3–M6 stay after M1/M2 and game play M7+ after — no reordering or extra wiring increment needed.
- 2026-12-13 lead: M1 increment session announced at 08:12 committed zero code (tree clean on bootstrap commits); no new wiring or fix increment added — M1 itself is the wiring item and no check failed, so PLAN.md is unchanged and M1 stays the top unchecked item.
- 2026-12-13 lead (this run): QA's tmux capture proves M1's TUI picture garbled (rows start at arbitrary columns, drift to col 96) while M1's check exits 0 — the check was weak; one `- [ ] fix:` item added above M1 with a strengthened capture-based check (verified able to fail on the current build), M1 itself unchanged underneath it.
- The loop's `script` pty is 0x0 here and hides col-64 drift; TUI picture assertions must use tmux with an explicit size (tmux 3.4 is available), as QA and the new fix check do.
- Evidence naming: `.ppm` is GOAL's mandated screenshot format and LESSONS.md allows `<check>.png (or .ppm)` — m1.ppm/m1.txt need no rename increment; stale evidence files from the prior branch in .git/openloop-evidence/ stay ignored.
