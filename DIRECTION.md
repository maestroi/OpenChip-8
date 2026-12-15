# DIRECTION — qwenchip-8 (XO-CHIP goal)

**Focus:** close M2 — its gate `sh -c './checks/xo2.sh'` already passes (measured RC=0 this run: checkmark column 0 diffs vs quirks.png, non-vacuous) — then M3: 00DN scroll-up so every 8-scrolling arrow lands inside its box for XO lores (`4`) and hires (`5`), proven by `sh -c './checks/xo3.sh'` (red today: 254/2048 vs lores-scrolling.png).

**Parked:** M5/M6 (Skyward, sound) and pixel-exact title-card/hires matching must not start before M4 MVP (Chicken Scratch plays in colour); the earlier goal's retired checks (fixsq, fixsq-steer-dot, m1-done-gate-inline) stay retired — never resurrect them; no golden may be recorded from our own output before it matches a reference; the `regression [ci]` item stays parked above M7 — `openloop ci` cannot pass before every xo gate is green.

**Watch:** battery all green (verify + m1–m12 + t1 + xo1/xo2) with only the red-first xo3–xo7 gates red, each owned by its milestone item — no repeat-failure pattern. Watch that M2's gate passing early does not strand the instruction set: 00DN is gated by xo3, planes/colour by xo4, F000/64 KB by xo5, and none of those may close on a vacuous run.

**Rulings:**
- fixsq / fixsq-steer-dot / m1-done-gate-inline are retired (superseded by `t1-speed` / `m1`): never resurrect or "fix" them; the retirements hold only while `t1-speed` and `m1` pass (CHECKS.md).
- m1/m7/m8/m10/fixsq/fxdan-ouch "stale check premise" class: the product is never weakened to satisfy those stale legs, and checks/ scripts are not an increment's edit target (devops updates only).
- The release itself (pushing a `v*` tag, publishing the GitHub Release) is a person's act: the plan prepares it (version bump, CHANGELOG section, release.yml) and never performs it.
- Lead 2026-12-15 run 2: the CI red (run 49436726575) is a pre-M1 push — its xo1/xo2/xo3 failure lines are the pre-M1 error text — and xo2–xo7 are red-first by design; xo1 passes on HEAD (measured). The `regression [ci]` item moves above M7: `openloop ci` can only pass once every gate is green (M2–M6 landed + M7's README section), so it is dependency order, not a regression to fix first; never weaken or skip the workflow's gates.
- Lead 2026-12-15 run 2: M2's check passes on HEAD before the full XO-CHIP instruction set is landed (00DN absent — xo3 red 254/2048); M2 stays unchecked and closes on its own check — its instruction-set substance is gated downstream by the outcome gates (00DN → xo3, planes/colour → xo4, F000/64 KB → xo5); no re-verify of M1 (xo1 re-measured green, m1–m12 + t1 all green).
- No new fix:/re-verify:/[ux] item this run: every red maps to an existing unchecked milestone item, the cap holds (two unchecked [ux] items stand), and m9's informational 4907/8192 square.png-crop residual stays a documented weak gate queued behind the [ux] cap.
- DIRECTION.md did not exist on this new-goal branch (bootstrapped 2026-12-15 with ACCEPTANCE.md/PLAN.md); created run 1, carrying the earlier goal's rulings above because they still bind.
