# DIRECTION — qwenchip-8 (XO-CHIP goal)

**Focus:** land the top devops harness item (checks/xo1.sh–xo7.sh + cached references from .git/openloop-ref/ into checks/expected/), then M1: `--platform xochip` runs end to end (unknown ROM grey at 1000 instr/frame, headless writes a P6 64x32 PPM, bad platform = one line + exit 1) — proven by `sh -c './checks/xo1.sh'`.

**Parked:** M5/M6 (Skyward, sound) and pixel-exact hires/title-card matching must not start before M4 MVP (Chicken Scratch plays in colour); the earlier goal's retired checks (fixsq, fixsq-steer-dot, m1-done-gate-inline) stay retired — never resurrect them; no golden may be recorded from our own output before it matches a reference.

**Watch:** first run of this goal — no repeat-failure pattern yet. Baseline verified 2026-12-15: ./verify.sh + checks/m1–m12.sh + t1.sh all exit 0; the single red is M1's `--platform xochip` ("unknown platform", exit 1). Keep the earlier goal's discipline: every increment lands with a measured checks/ gate and cached references.

**Rulings:**
- fixsq / fixsq-steer-dot / m1-done-gate-inline are retired (superseded by `t1-speed` / `m1`): never resurrect or "fix" them; the retirements hold only while `t1-speed` and `m1` pass (CHECKS.md).
- m1/m7/m8/m10/fixsq/fxdan-ouch "stale check premise" class: the product is never weakened to satisfy those stale legs, and checks/ scripts are not an increment's edit target (devops updates only).
- The release itself (pushing a `v*` tag, publishing the GitHub Release) is a person's act: the plan prepares it (version bump, CHANGELOG section, release.yml) and never performs it.
- Lead 2026-12-15: baseline re-verified all-green this run (verify + m1–m12 + t1, one run each, all RC=0); the only failing check is M1's `--platform xochip` (observed `error: unknown platform "xochip": expected chip8 or schip`, exit 1) and equivalent unchecked lines (harness item, M1 item) already exist, so no new fix:/re-verify: item was added and PLAN.md stands unchanged.
- DIRECTION.md did not exist on this new-goal branch (bootstrapped 2026-12-15 with ACCEPTANCE.md/PLAN.md); created this run, carrying the earlier goal's rulings above because they still bind.
