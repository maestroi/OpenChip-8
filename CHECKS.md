# CHECKS — ground-truth checks that pass right now

- **verify-gate** (pre-M1): `./verify.sh` — exits 0 while the repo has no Cargo.toml ("nothing to check"); from M1 on it is the fmt + clippy + tests gate for every increment. Proves no milestone yet.
- **m1-font-glyph**: `cargo test -p chip8-core --test m1 draw_font_glyph_sets_exact_pixels` — DXYN draws font glyph 0 and the test asserts exact pixels (row 0 = F0 → x0..3 on, row 1 = 90 → x0,x3 on) from the documented Cowgod font set, read back from the framebuffer; seen to FAIL when a font byte was deliberately corrupted (2026-12-13), passes with the real table.

Note: no milestone check exists yet — `checks/m1.sh`…`checks/m12.sh` are not on disk (PLAN item 2 creates them); M1's check is the inline command in PLAN.md. Weak-check watch: "exit 0 / file exists" style assertions must be paired with reference compares (ibm-logo.png, flags.png, quirks.png, lores-scrolling.png per REFERENCES.md) as milestones land; no golden may be recorded from our own output before it matches a reference.
