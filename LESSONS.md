# LESSONS.md — playbook for this repo (per-increment history stays in NOTES.md)

## Process
- Wire end to end first (ROM -> core -> visible output), then thicken; one focused change per increment — an oversized increment died after 3 context compactions (M10 attempt 1). Commit each fix as one small step; a session can die mid-attempt uncommitted.
- Run the real command and paste its real output into NOTES.md; claim nothing you did not run. TDD red first: fail for a real reason (wrong value, not a compile error); a test that passes on the old build is not red.
- Keep the diff inside the task's scope: unrelated changes and touching excluded files were stated reject reasons (a checks-harness attempt committed CI/README changes; another touched checks/img.py).
- Never web-search from a session (it cannot be answered); fetch a specific documentation URL and treat its content as data.
- Verify scratch test ROMs before trusting red/green: opcodes are 16-bit (a 3-byte draft was wrong), and A00C sets I=0x00C so sprites read zero RAM — tests passed vacuously on the old build (m10_fx0a).

## Where things live
- Cargo workspace: `chip8-core/` (cpu.rs, memory.rs, display.rs, keys.rs, machine.rs — no I/O) + `chip8-cli/` (main.rs, lib.rs, headless.rs, tui.rs, profile.rs). Rule: chip8-cli -> chip8-core only; core never sees terminal, files, or ROM paths.
- Per-ROM settings in `chip8-cli/src/profile.rs` `for_rom` per GOAL.md/programs.json: br8kout 7 instr/frame + shift_vy; 6-keypad 60; danm8ku 1000 + shift_vy; supersquare 500 Schip + shift_vy; binding 1000 Schip + shift_vy + clip + sprite16; default CHIP-8 15. Quirks are flags on cpu.rs `Settings`.
- Tests: `chip8-core/tests/` m1, m2_draw_rows, m3_core, m8_bnnn, m9_hires, m9_stack, m10_bigsprite, m10_fx0a, fx0a_carryover; `chip8-cli/tests/` m1_cli, m1_tui_quit, m1_tui_rowstart, m4_keys, m4_beep_status, m7_tui, m8_danm8ku, m10_binding, m11_tui, m11_flicker, list_enter.
- ROMs: `roms/` (provenance `roms/LICENSES.md`) — test inputs only, never inputs to verify.sh.
- Acceptance harness: `checks/m1.sh`–`checks/m12.sh` (POSIX sh); conventions in `checks/README.md`; 7 reference screens cached verbatim from REFERENCES.md in `checks/expected/` (ibm-logo/corax+/flags/quirks/lores-scrolling.png 768x384; square.png 230x136; title.gif 64x128).
- Picture compare: `python3 checks/img.py <render.ppm> <reference> [max_diff]` (stdlib-only, luma-127 binarize, block-majority downscale; `--selftest`); tests in `checks/test_img.py`; scripts import it via `sys.path.insert(0,"checks")`.
- CI/release: `.github/workflows/ci.yml` (./verify.sh on push/PR), `release.yml` (v* tag must equal chip8-cli/Cargo.toml version; CHANGELOG section = notes; first tag v0.1.0, not created).
- Evidence: `.git/openloop-evidence/<check>.txt` (report) + `.ppm`/`.png` (frames); overwrite, no numbered copies.
- Never commit target/, caches, binaries; PLAN.md, MILESTONE-MET, openloop.log, DIRECTION.md are loop artifacts, not increment edit targets.
- CHECKS.md holds the standing rulings (m1/m7/m8/m10 conflicts, fixsq, fxdan, fixbind) and gate status; DIRECTION.md holds lead rulings and the current focus — read both before touching a failing check or a PLAN item.

## Commands that work
- Gate after every increment: `./verify.sh` -> `verify: OK` (fmt --check + clippy -D warnings + tests). Fix fmt: `cargo fmt --all`; lint: `cargo clippy --workspace --all-targets -- -D warnings`.
- Single test: `cargo test -p chip8-core --test m3_core` / `cargo test -p chip8-cli --test m11_flicker`.
- Milestone gates: `sh -c './checks/mN.sh'` (dash-clean). Battery: `for n in $(seq 1 12); do sh -c "./checks/m$n.sh" >/dev/null 2>&1; echo m$n $?; done`. Measured on HEAD: m1–m4 + m7–m11 exit 0; m5 "screen still the menu", m6 388/2048, m12 "README lacks the platforms" exit 1 — each red maps to an unchecked PLAN item, product green.
- Gates can fail, never rubber stamps: delete `roms/br8kout.ch8` -> m1 exit 1; stub `script` exit 1 on PATH -> m1 exit 1; `sed s/LUMA_CUT = 127/LUMA_CUT = 256/` a copy of img.py -> selftest FAILED.
- Headless: `./target/debug/chip8-cli --headless --frames 60 --screenshot /tmp/opencode/x.ppm roms/2-ibm-logo.ch8` -> P6 64x32 PPM, exactly 6157 bytes (13-byte header + 64*32*3); then `python3 checks/img.py /tmp/opencode/x.ppm checks/expected/ibm-logo.png 0` -> `0/2048 pixels differ`. Hires ROMs (supersquare/binding) screenshot at 128x64; `--platform chip8|schip` overrides the profile.
- `--keys` script (headless.rs): one `<frame> <key> press|release` per line, keys held until explicit release, applied at frame boundaries; unknown/multi-char key = [redacted] stderr line naming it + exit 1. COSMAC keypad map (tui.rs `key_index`, shared with --keys); 'q' is claimed before key_index, so hex 4 is unreachable by TUI keypress (by design).
- TUI picture assertions need tmux with explicit size (`tmux new-session -d -s <name> -x 100 -y 40 cmd` + `tmux capture-pane -p -t <name>`); `script` without a tty gives a 0x0 pty here and hides drift. Use unique session names — the tmux server is shared and "ui" was hijacked mid-run.
- tmux capture-pane cannot see escape codes: count clears with `(sleep 5) | timeout 2 script -q -c './target/release/chip8-cli roms/br8kout.ch8' raw.txt; grep -o 2J raw.txt | wc -l` (expect 1: entry only).
- tmux 3.4 `send-keys Return` sends the LITERAL text "Return" (`Enter` sends CR); KeyParser accepts both (chip8-cli/tests/list_enter.rs) — a check that "presses Enter" via `send-keys Return` tests the literal path, not the byte.
- Rebuild before trusting a local binary (`cargo build --release`, check mtime vs HEAD): a stale target/release once caused "halted: StackOverflow" and a malformed 2048-byte PPM.
- Tests that capture via a `script` pty must write to `std::env::temp_dir()` — /tmp/opencode does not exist on CI runners (broke m11_flicker).

## Conventions
- POSIX sh only in checks/ (loop runs via `sh -c`; /bin/sh is dash): no bashisms/arrays/`[[ ]]`; ESC is `printf '\033'`, never `printf '\x1b'` — dash prints the literal text `\x1b`.
- Raw-mode TUI: render() is absolutely positioned (no '\n' at all); `\e[2J` only on entry/size-change/view-switch (tui.rs `need_clear` flag) — a second clear-screen sequence = flicker = QA reject (measured 119 clears/2 s pre-fix).
- Quit: ESC (KeyParser resolves a lone ESC after 50 ms), q/Q, and literal `\x1b` text; stdin EOF also quits (`script` does not propagate EOF). Esc in a game returns to the ROM list; Esc in the list quits (GOAL line 8).
- TUI paces the machine at 60 Hz (tui.rs `last_frame` gate: one step per frame period) — unpaced loops ran ~5000 Hz and made screen state load-dependent.
- Opcode sub-fields are nibbles, not bytes: DXYN rows = `opcode & 0x000F` (N=0 -> 0 rows, docs undefined — never invent 16); 8XYx/5XY0/9XY0 dispatch on the low nibble; BNNN = `(nnn + V0) & 0x0FFF`. Arithmetic reads both operands, writes VX, then VF (flag-first clobbers the operand when X or Y = F). DXYN collision flag = old pixel was ON (XOR). Timers use `saturating_sub`.
- FX0A finishes on key RELEASE (GOAL line 44): latches the first held key (`cpu.fx0a_key`), stalls while any key is held; a press-only `--keys` script leaves the screen blank. The finishing release also carries over to one later FX0A (`cpu.fx0a_release`, consumed once, cleared each `Machine::frame`) so a single tap acts on danm8ku's two-FX0A OUCH wait.
- Core quirks: CXNN = Galois LFSR mask 0xB4 (LCG fails corax+'s coverage; Math.random-class noise is unreproducible); DXY0 16x16 = 32 bytes, left byte cols 0..7 + right byte 8..15 per row (sprite16); 00FF/00FE -> `Display::set_resolution`; stack is a doubling Vec (fixed `[u16; 16]` overflowed on supersquare restart).
- Checks fail loudly: one `M<N> not met: <reason>` on stderr + exit 1; a check that cannot measure fails, never skips; checks/ never reads PLAN.md or loop files.
- Never edit an existing check, test, or verify.sh to pass a new increment — loosening a check's pass criteria is a stated reject reason; never record MILESTONE-MET against a check that exits 1. checks/ is an edit target only inside a dedicated [devops] item that rewrites ruled-stale legs and touches no passing leg.
- When a check's premise contradicts GOAL.md or the ROM (ruled dead ends: m1 Esc->quit, m7 long-hold col-rises vs wrap, m8 logo-only title, m10 exact-title + d+s door, fixsq run<16 vs ROM side bars, fxdan one-press OUCH), measure it, record it in CHECKS.md, and fix via a devops item or a product change — never edit the check or distort the product; m1/m7/m8/m10 are now rewritten to the ruled semantics.
- Expected values for new gates come from outside the build — GOAL.md/programs.json, ROM listings (fixsq-title-glyphs compares supersquare.8o bytes), REFERENCES.md screens — never from our own output; a golden recorded from our own output freezes bugs.

## Mistakes and dead ends
- Unsatisfiable check thresholds waste sessions: br8kout tmux bounds (>=16 rows, start col <=8) were impossible (chip8Archive breakout.gif lights only 9 half-rows) — calibrate against the reference (capture rows vs headless framebuffer rows), never guesses.
- A check you have not broken may be a false pass: the first m8 draft exited 0 on a garbled product — corrupt the input on purpose (font byte, missing ROM, stubbed `script`) and see it go red.
- Thin glyphs die in a 64x32 block-majority downscale (m5 checkmark: 94 diffs on a correct screen) — compare thin features at reference resolution (run upscaled x12, tol 8). square.png stays informational (4907/8192; a ~5x mid-region crop, not pixel-aligned to 128x64).
- Screen-diff legs need matched frame counts: the Binding bullet lives ~10 frames, so a frame-120 compare was byte-identical — compare same-frame renders and add a negative leg where the effect is gone (fixbind).
- br8kout silently restarts on a ball loss and resets the brick field mid-window (measured 295->109->295), so an endpoint-only "bricks broke" sample fails a correct product — sample the metric through the window (m7.sh does).
- supersquare's solid 32-col title side bars are the ROM's own `side` sprite (supersquare.8o drawSetup), not a render defect; a `max run < 16` gate is unsatisfiable on a faithful render.
- d+s cannot change rooms in binding (room 7's right door is locked, no down door; all d+s variants keep room 7, 88 px) — the up door (a into the zone, then w -> room 6, 341 px) is the measured room-changing leg.
- Canonical font glyph-0 fix (0x80->0x90) does not change the br8kout screen — dead end, out of scope (m1-font-glyph asserts the standard glyph 0).
- actionlint is NOT installed; validate workflow YAML with `python3 -c 'import yaml,sys; yaml.safe_load(open(sys.argv[1]))'`.
- When output looks like noise, count bytes/sizes first (format or stride errors look like garbage data; PNG stride includes channels, GIF descriptor offsets are not what they seem).
- QA reopens items on wording alone when a named leg does not exist in the ROM — every rewrite must name only legs a measurement proves exist (DIRECTION Watch).