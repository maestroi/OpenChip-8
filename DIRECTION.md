# DIRECTION

**Focus:** M11 — the no-args ROM-list TUI, the last missing piece of a product a person can use: `./checks/m11.sh` must exit 0 (list with titles/platform/how-to, arrows+Enter start a game, half-block screen + status line, too-small message, mid-run resolution redraw, Esc→list and q leave the terminal exactly as it was). It is the top unchecked item because m7's only failing leg today is "Esc quit the game instead of returning to the ROM list" — the list is what M7 needs to close (`./checks/m7.sh`).

**Parked:** M8–M10 (games) and M5/M6 (pixel-exact test-ROM conformance) until M11 lands — m7/m11 share the frontend, and conformance goes after the MVP; no new `fix:`/`re-verify:`/`[ux]` items while the three unchecked `[ux]` items stand; never edit a check's thresholds to pass (a prior session was rejected for loosening one).

**Watch:** gates fail one cause at a time and m9+m10 share it (both "dimensions '64 32', want 128 64" — SUPER-CHIP hires/profile), m8's logo-rows failure is the per-game profile (I unchanged), so one per-ROM profile table is the lever for three gates; the TUI loop calls frame() at ~5000 Hz yet m7's paddle and brick legs pass, so leave pacing alone until a check says otherwise; m5's "screen still the menu" is a menu-key/profile gap, not a drawing gap.

**Rulings:**
- The loop's `script` pty is 0x0 here and hides col-64 drift; TUI picture assertions must use tmux with an explicit size (tmux 3.4 is available), as QA and the new fix check do.
- Evidence naming: `.ppm` is GOAL's mandated screenshot format and LESSONS.md allows `<check>.png (or .ppm)` — m1.ppm/m1.txt need no rename increment; stale evidence files from the prior branch in .git/openloop-evidence/ stay ignored.
- 2026-12-13 lead: m1–m4 pass (verify.sh OK; m2/m3/m4 exit 0) and m5–m12 fail with their own reasons, every one already covered by an unchecked PLAN item — so no new increment was added for a failing check this run.
- 2026-12-13 lead: PLAN reordered to dependency order — M11 above M7 (m7's only failing leg is the missing ROM list), games M8–M10 next, then M5/M6 conformance below the MVP per the MVP-first rule; the earlier "M3–M6 correctness before M7+" order is retired now that M3/M4 are done.
- 2026-12-13 lead: m7's paddle-slide and brick/speed legs pass on the current build, so the TUI key map and game loop are good enough for M7; do not pre-emptively retime the loop.
- 2026-12-13 lead: weak checks (m4 injectivity-only, m7 speed-from-below and heuristic picture leg, m9 structural title, m10 game-over menu ungated) are recorded in CHECKS.md and get a strengthening increment only after a `[ux]` item closes.
- 2026-12-13 lead: re-ran every gate once each (verify.sh OK; m1–m4 exit 0; m5 "screen still the menu", m6 388/2048, m7 Esc→list, m8 16-row title, m9/m10 dims 64x32, m11 no ROM list, m12 README platforms) — identical to the recorded state, every failure already an unchecked item, plan order stands, PLAN.md unchanged; the m1 fidelity fix is closed `[x]` in PLAN-archive.md with its reference-based thresholds (QA-verified pass), and the stale CHECKS.md pointer to a "top fix: item" was corrected to match.
