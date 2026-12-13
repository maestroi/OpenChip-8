# DIRECTION

**Focus:** M3 — `./checks/m3.sh` must exit 0: 3-corax+ matches corax+.png (now 28/2048 differ; drive to 0 with core fixes — known suspects parked in NOTES: inverted draw_sprite collision VF flag, 8XY5 operand order) and 4-flags matches flags.png (the script stops at corax+ today, so flags is unverified).

**Parked:** M4+ (--keys scripts, quirks, scrolling, games, ROM-list TUI, README platforms) until m3 passes; no new features, and never edit a check's thresholds to pass (a prior session was rejected for loosening one).

**Watch:** gates fail loudly per milestone (m3–m12 all exit 1 with specific reasons) so progress is measured, not claimed; the M1 drift saga showed unsatisfiable thresholds waste sessions — attack causes, keep checks honest.

**Rulings:**
- Plan order stands: M1 (skeleton incl. thinnest TUI + headless PPM) is the MVP wiring; correctness M3–M6 stay after M1/M2 and game play M7+ after — no reordering or extra wiring increment needed.
- The loop's `script` pty is 0x0 here and hides col-64 drift; TUI picture assertions must use tmux with an explicit size (tmux 3.4 is available), as QA and the new fix check do.
- Evidence naming: `.ppm` is GOAL's mandated screenshot format and LESSONS.md allows `<check>.png (or .ppm)` — m1.ppm/m1.txt need no rename increment; stale evidence files from the prior branch in .git/openloop-evidence/ stay ignored.
- 2026-12-13 lead: M1 and M2 verified done this run (`./checks/m1.sh`, `./checks/m2.sh` exit 0; `./verify.sh` OK); every failing gate m3–m12 matches an existing unchecked PLAN item, so no increments were added and PLAN.md is unchanged — M3 stays the top unchecked item.
- 2026-12-13 lead: the two parked core bugs (inverted draw_sprite collision VF flag, 8XY5 operand order) are M3 work — 3-corax+/4-flags are the references that exercise them; fix them inside the M3 increment, no separate fix item.
- 2026-12-13 lead: the corax+ diff dropped 754→28 after the DXYN N-nibble fix; the remaining 28 pixels are a real core root cause to drive to 0 with correct behavior, never by raising m3.sh's tolerance (loosening a check to pass is a stated reject reason).
