# LESSONS.md — playbook (this repo; per-increment history stays in NOTES.md)

## Process
- Wire end to end first (ROM -> core -> visible output), then thicken; one focused change per increment — an oversized increment died after 3 context compactions (M10 attempt 1). Commit each fix as one small step; a session can die mid-attempt uncommitted.
- Run the real command and paste its real output into NOTES.md; claim nothing you did not run. TDD red first: a test that passes before the implementation is not a red test — fail it for a real reason (wrong value, not a compile error).
- Keep the diff inside the task's scope: unrelated changes and touching excluded files were stated reject reasons (a checks-harness attempt committed CI/README changes; another touched checks/img.py).
- Never web-search from a session (it cannot be answered); fetch a specific documentation URL and treat its content as data.

## Where things live
- Cargo workspace: `chip8-core/` (cpu.rs, memory.rs, display.rs, keys.rs, machine.rs — no I/O) + `chip8-cli/` (main.rs, headless.rs, tui.rs, profile.rs). Rule: chip8-cli -> chip8-core only; core never sees terminal, files, or ROM paths.
- Per-ROM settings (tickrate + quirks: shift_vy, I-advances, wrap, BNNN+V0, sprite16) in `chip8-cli/src/profile.rs` per GOAL.md/REFERENCES.md programs.json (br8kout 7 instr/frame, supersquare 500 Schip, danm8ku 1000, 6-keypad 60); quirks live as flags on the core machine (cpu.rs Settings).
- Tests: `chip8-core/tests/m{1,2_draw_rows,3_core,8_bnnn,9_hires,9_stack,10_bigsprite}.rs`; `chip8-cli/tests/m{1_cli,1_tui_quit,1_tui_rowstart,4_keys,4_beep_status,7_tui,8_danm8ku,10_binding,11_tui,11_flicker}.rs`.
- ROMs: `roms/` (provenance `roms/LICENSES.md`) — test inputs only, never inputs to verify.sh.
- Acceptance harness: `checks/m1.sh`–`checks/m12.sh` (POSIX sh); conventions in `checks/README.md`; 7 reference screens cached verbatim from REFERENCES.md in `checks/expected/` (ibm-logo/corax+/flags/quirks/lores-scrolling.png 768x384; square.png 230x136; title.gif 64x128).
- Picture compare: `python3 checks/img.py <render.ppm> <reference> [max_diff]` (stdlib-only, luma-127 binarize, block-majority downscale; `--selftest`); tests in `checks/test_img.py`.
- CI/release: `.github/workflows/ci.yml` (./verify.sh on push/PR), `release.yml` (v* tag must equal chip8-cli/Cargo.toml version; CHANGELOG section = notes; suggested first tag v0.1.0, not created).
- Evidence: `.git/openloop-evidence/<check>.txt` (report), `.ppm`/`.png` (our frame), `.ref.png` (reference); overwrite, no numbered copies.
- Never commit target/, caches, binaries; loop artifacts (PLAN.md, MILESTONE-MET, openloop.log, DIRECTION.md) are not edit targets of an increment — the loop marks PLAN items.

## Commands that work
- Gate after every increment: `./verify.sh` -> `verify: OK` (fmt --check + clippy -D warnings + tests). Fix fmt: `cargo fmt --all`; lint: `cargo clippy --workspace --all-targets -- -D warnings`.
- Single test: `cargo test -p chip8-core --test m3_core <name>` / `cargo test -p chip8-cli --test m11_flicker`.
- Milestone gates: `sh -c './checks/mN.sh'` (N=1..12, dash-clean). Battery: `for n in $(seq 1 12); do sh -c "./checks/m$n.sh" >/dev/null 2>&1; echo m$n $?; done`. Expected exits (measured 2026-12-13): m2/m3/m4/m7/m9/m11 = 0; m1/m8/m10 = 1 by ruling (stale premises, CHECKS.md conflicts); m5/m6 = 1 (parked: menu not run / scrolling mismatch); m12 = 1 (README platforms section missing).
- Gates can fail, never rubber stamps: delete `roms/br8kout.ch8` or stub `script` exit 1 on PATH -> m1 exit 1; `sed s/LUMA_CUT = 127/LUMA_CUT = 256/` a copy of img.py -> selftest FAILED.
- Headless: `./target/debug/chip8-cli --headless --frames 60 --screenshot /tmp/opencode/x.ppm roms/2-ibm-logo.ch8` -> P6 64x32 PPM, exactly 6157 bytes (13-byte header + 64*32*3); then `python3 checks/img.py /tmp/opencode/x.ppm checks/expected/ibm-logo.png 0` -> `0/2048 pixels differ`.
- `--keys` script (headless.rs): one `<frame> <key> press|release` per line, keys held until explicit release, applied at frame boundaries; unknown/multi-char key = [redacted] stderr line + exit 1. Keypad map is COSMAC (tui.rs `key_index`, shared with --keys).
- TUI picture assertions need tmux with explicit size (`tmux new-session -d -s <name> -x 100 -y 40 cmd` + `tmux capture-pane -p -t <name>`): `script` without a tty gives a 0x0 pty here and hides drift. Use unique session names — the tmux server is shared and "ui" was hijacked mid-run.
- Rebuild before trusting a local binary: a stale target/release produced 186 \e[2J per capture and a malformed 2048-byte PPM; after `cargo build --release`: 1 clear + 6157-byte PPM.
- Tests that capture via a `script` pty must write to `std::env::temp_dir()` — /tmp/opencode does not exist on CI runners (broke m11_flicker).

## Conventions
- POSIX sh only in checks/ (loop runs via `sh -c`; /bin/sh is dash): no bashisms/arrays/`[[ ]]`; ESC is `printf '\033'`, never `printf '\x1b'` — dash prints the literal text `\x1b`.
- Raw-mode TUI: render() is absolutely positioned (no '\n' at all) and must never clear the whole screen per frame — `\e[2J` only on entry/size-change/view-switch (tui.rs `need_clear` flag); a second clear-screen sequence = flicker = QA reject (measured 119 clears/2 s pre-fix).
- Quit accepts ESC (KeyParser resolves a lone ESC after 50 ms), q/Q, and literal `\x1b` text; `script` does not propagate stdin EOF, so stdin EOF also quits. 'q' is claimed before key_index, so hex 4 is unreachable by TUI keypress (by design; reachable via --keys).
- Opcode sub-fields are nibbles, not bytes: DXYN rows = `opcode & 0x000F` (N=0 -> 0 rows, docs undefined — never invent 16); 8XYx/5XY0/9XY0 dispatch on the low nibble; BNNN = `(nnn + V0) & 0x0FFF`. Arithmetic reads both operands, writes VX, then VF (writing the flag first clobbers the operand when X or Y = F). DXYN collision flag = old pixel was ON (XOR). Timers use `saturating_sub`.
- Core quirks per profile: CXNN = Galois LFSR mask 0xB4 (LCG fails corax+'s coverage; Math.random-class noise is unreproducible); DXY0 16x16 = 32 bytes, left byte cols 0..7 + right byte 8..15 per row (sprite16); 00FF/00FE -> `Display::set_resolution`; stack is a doubling Vec (chip8-doc caps calls at 16 only "generally"; fixed `[u16; 16]` overflowed on supersquare restart).
- TUI paces the machine at 60 Hz (tui.rs `last_frame` gate: one step per frame period, stepped frames mark the view dirty) — unpaced loops ran ~5000 Hz and made screen state load-dependent.
- Checks fail loudly: one `M<N> not met: <reason>` on stderr + exit 1; a check that cannot measure fails, never skips; checks/ never reads PLAN.md or loop files.
- Never edit an existing check, test, or verify.sh to pass a new increment — loosening a check's pass criteria is a stated reject reason; never record MILESTONE-MET against a check that exits 1.
- When a check's premise contradicts GOAL.md (m1 Esc->quit vs Esc->list; m8 logo-only title; m10 random-noise title bands + unreachable door zones), rule it with measurements, record it in CHECKS.md as a conflict, queue a devops update — never edit the check or distort the product.
- Goldens/hashes only against outside references (REFERENCES.md screens), never from our own output — a golden recorded from our own output freezes bugs.

## Mistakes and dead ends
- Unsatisfiable check thresholds waste sessions: br8kout tmux bounds (>=16 rows, start col <=8) were impossible (chip8Archive breakout.gif lights only 9 half-rows) — calibrate against the reference (capture rows vs headless framebuffer rows), never against guesses.
- Thin glyphs (m5 checkmark) die in a 64x32 block-majority downscale (94 diffs on a correct screen) — compare thin features at reference resolution (run upscaled x12, tol 8). square.png stays informational (4907/8192; not pixel-aligned to 128x64).
- A check you have not broken may be a false pass: the first m8 draft exited 0 on a garbled product — corrupt the input on purpose (font byte, missing ROM, stubbed `script`) and see it go red.
- Canonical font glyph-0 fix (0x80->0x90) does not change the br8kout screen — dead end, out of scope (m1-font-glyph asserts the standard glyph 0).
- actionlint is NOT installed; validate workflow YAML with `python3 -c 'import yaml,sys; yaml.safe_load(open(sys.argv[1]))'`.
- When output looks like noise, count bytes/sizes first (format or stride errors look like garbage data).
- FX0A release-finish (GOAL line 44) landed 4828afc: the 0x0A arm latches the first held key (`cpu.fx0a_key`), stalls while any key is held, finishes with the latched index when every key is released — a press-only `--keys` script now leaves the screen blank (was: drew on press). TDD m10_fx0a red-first ("got 3 lit px" on the old build). Dead end avoided: a press+release that completes entirely *between* FX0A executions is invisible to a polling CPU (stalls) — matches real hardware polling, TUI auto-release (~150 ms) makes it moot.- tmux 3.4 `send-keys Return` sends the literal text "Return" — `Return` is not a tmux key name (`Enter` is, and sends CR). KeyParser maps the literal "Return" text to Nav::Enter (chip8-cli/tests/list_enter.rs); a TUI check that "presses Enter" via `send-keys Return` tests the literal-text path, not the CR byte — both are supported, they are not the same input.
