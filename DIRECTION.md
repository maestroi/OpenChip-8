# DIRECTION

**Focus:** M11, QA-reopened: kill the per-frame full-screen clear. render() must overwrite rows in place — at most one `\e[2J` on entry/size change, none per frame (QA b90e680 counted 119 in 2 s; tui.rs render() pushes "\x1b[2J" on every ~60 Hz pass). Proof: `./checks/m11.sh && (sleep 5) | timeout 2 script -q -c "./target/debug/chip8-cli roms/br8kout.ch8" /tmp/opencode/flicker.txt >/dev/null 2>&1; test $(grep -o "$(printf "\033")\[2J" /tmp/opencode/flicker.txt | wc -l) -le 1` — stdin must stay open via `(sleep 5) |` or the app EOF-quits and the count reads vacuously 1; the leg was verified to fail (119) on the current build.

**Parked:** M8–M10 and M5/M6 until M11 lands (m7/m11 share the frontend; conformance after the MVP); no new fix:/re-verify:/[ux] items while the three unchecked [ux] items stand — that includes the m1.sh devops update (stale Esc legs), queued right after them; never edit a check's thresholds to pass.

**Watch:** gates fail one cause at a time: m9+m10 share the hires/profile cause ("64 32" want "128 64") and m8's 16-row title is the I-unchanged profile — one per-ROM profile table is the lever for three gates; today m7's paddle leg failed with D moving the paddle LEFT (col 48→18) after prior runs passed — a direction bug masked as a flake, so make D→right deterministic when M7 is worked, still no pre-emptive retiming; m5's "screen still the menu" is a menu-key/profile gap, not a drawing gap.

**Rulings:**
- The loop's `script` pty is 0x0 here and hides col-64 drift; TUI picture assertions must use tmux with an explicit size (tmux 3.4 is available), as QA and the new fix check do.
- Evidence naming: `.ppm` is GOAL's mandated screenshot format and LESSONS.md allows `<check>.png (or .ppm)` — m1.ppm/m1.txt need no rename increment; stale evidence files from the prior branch in .git/openloop-evidence/ stay ignored.
- PLAN reordered to dependency order — M11 above M7 (m7 needs the ROM list), games M8–M10 next, then M5/M6 conformance below the MVP per the MVP-first rule.
- Weak checks (m4 injectivity-only, m7 speed-from-below and heuristic picture leg, m9 structural title, m10 game-over menu ungated) are recorded in CHECKS.md and get a strengthening increment only after a `[ux]` item closes.
- 2026-12-13 lead run 2: m1.sh's failing Esc legs (5–6) are stale pre-M11 check code, not a product bug — GOAL ("Esc returns to the list; Esc in the list quits") wins; the m1.sh devops update is queued behind the three [ux] items (cap forbids a new fix:/re-verify: item while they stand), and the [x] harness item's failing check is this known conflict, so no re-verify item.
- 2026-12-13 lead run 2: M11 stays the top unchecked item with QA's no-flicker criterion folded into it and its check strengthened inline (the 2J-count leg, verified failing at 119 on the current build); m11.sh alone is weak on flicker — recorded in CHECKS.md (m11-flicker).
- 2026-12-13 lead run 2: today's m7 paddle-leg failure (D slid the paddle left, col 48→18) supersedes the earlier "paddle legs pass" ruling — treat D→right as a deterministic requirement of M7, not a rerun flake; still no pre-emptive loop retiming.
