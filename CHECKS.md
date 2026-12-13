# CHECKS — ground-truth checks that pass right now

- **verify-gate** (pre-M1): `./verify.sh` — exits 0 while the repo has no Cargo.toml ("nothing to check"); from M1 on it is the fmt + clippy + tests gate for every increment. Proves no milestone yet.

Note: no milestone check exists yet — `checks/m1.sh`…`checks/m12.sh` are not on disk (PLAN item 2 creates them); M1's check is the inline command in PLAN.md. Weak-check watch: "exit 0 / file exists" style assertions must be paired with reference compares (ibm-logo.png, flags.png, quirks.png, lores-scrolling.png per REFERENCES.md) as milestones land; no golden may be recorded from our own output before it matches a reference.
