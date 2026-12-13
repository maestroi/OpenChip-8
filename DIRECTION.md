# DIRECTION

**Focus:** M4 — `./checks/m4.sh` must exit 0: headless `--keys` script support (frame number, keyboard key, press/release) so 6-keypad.ch8 lights all 16 keys on the GOAL map (1 2 3 4 / Q W E R / A S D F / Z X C V) and 7-beep shows the beep marker; m4, m5 and m6 all fail today on this same missing capability ("--keys script support lands in M4"), so M4 unblocks three gates at once.

**Parked:** M5+ (quirks both ways, scrolling, the four games, ROM-list TUI, README platforms) until m4 passes; no new features, and never edit a check's thresholds to pass (a prior session was rejected for loosening one).

**Watch:** gates fail one missing capability at a time in dependency order — m4/m5/m6 die on the same `--keys` gap, so attack that single cause, not scattered work; m7 fails differently (tmux TUI keys, paddle never slides) and stays inside M7; the TUI loop runs frame() at ~5000 Hz not 60 Hz (NOTES/LESSONS) which will matter for M7's speed gate — fix it when M7 comes, not before.

**Rulings:**
- Plan order stands: M1 (skeleton incl. thinnest TUI + headless PPM) is the MVP wiring; correctness M3–M6 stay after M1/M2 and game play M7+ after — no reordering or extra wiring increment needed.
- The loop's `script` pty is 0x0 here and hides col-64 drift; TUI picture assertions must use tmux with an explicit size (tmux 3.4 is available), as QA and the new fix check do.
- Evidence naming: `.ppm` is GOAL's mandated screenshot format and LESSONS.md allows `<check>.png (or .ppm)` — m1.ppm/m1.txt need no rename increment; stale evidence files from the prior branch in .git/openloop-evidence/ stay ignored.
- 2026-12-13 lead: M3 verified done this run (`./verify.sh` OK; `./checks/m1.sh`, `m2.sh`, `m3.sh` exit 0; corax+ and flags 0/2048 vs references); every failing gate m4–m12 matches an existing unchecked PLAN item, so no increments were added and PLAN.md is unchanged — M4 is the top unchecked item.
- 2026-12-13 lead: m7.sh drives the TUI via tmux send-keys, so its "paddle did not slide with D" is TUI key-input work inside M7, not M4's `--keys` gap; M4 comes first because it gates m4, m5 and m6.
