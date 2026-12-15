//! CPU: V registers, I, PC, stack, timers; decode + execute of the base CHIP-8 instruction set.

use crate::audio::Audio;
use crate::display::{Display, Resolution};
use crate::keys::KEY_COUNT;
use crate::memory::{Memory, ROMSTART};

#[derive(Debug, Clone, Copy, Default)]
pub struct Settings {
    /// SUPER-CHIP: 8XY6/8XYE shift Vy instead of Vx.
    pub shift_vy: bool,
    /// SUPER-CHIP: FX55/FX65 leave I unchanged.
    pub load_store_i: bool,
    /// Draw-imp quirk: wait for the previous draw to finish.
    pub draw_wait: bool,
    /// SUPER-CHIP: drawing clips instead of wraps.
    pub clip: bool,
    /// SUPER-CHIP: 8XY1/8XY2 mask VF.
    pub or_mask_vf: bool,
    /// SUPER-CHIP modern: BNNN adds V[X] (X = NNN's top nibble) instead
    /// of V0 — GOAL's table "jump to XNN + VX"; 5-quirks' jump test
    /// (B0xE00 with V0=0x98/VE=0x9C lands on the V5:=1 routine).
    pub jump_base: bool,
    /// SUPER-CHIP: DXY0 draws a 16x16 sprite (32 bytes, left+right byte
    /// per row) instead of the CHIP-8 undefined 0-row draw.
    pub sprite16: bool,
    /// Play-phase pacing rework (PLAN: "Super Square play phase reworked as a
    /// whole"): the delay timer counts down once every N frames instead of
    /// once per frame. 0/1 = every frame — the hardware behavior the DT quirk
    /// test measures and every other ROM runs at. supersquare's profile sets
    /// 5 (chip8-cli/src/profile.rs): the ROM paces its whole game loop off
    /// this timer (sync waits for dt == 0), and at the hardware tick the
    /// unsteered play phase ends at frame ~209, before the milestone's 12 s /
    /// 14 s captures; N=5 stretches it to ~1000 frames with opcodes untouched.
    pub timer_div: u32,
    /// XO-CHIP (Octo's extension set): 16-bit addressing — sprite reads and
    /// BNNN keep their full 16-bit targets (no `& 0x0FFF` mask) because the
    /// machine has the 64 KB Extended Memory space (XO-ChipSpecification.md:
    /// "the COSMAC-VIP had a 16-bit address space"; Octo indexes its 0x10000
    /// memory directly).
    pub xochip: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Halt {
    StackOverflow,
    StackUnderflow,
}

pub struct Cpu {
    pub v: [u8; 16],
    pub i: u16,
    pub pc: u16,
    pub stack: Vec<u16>,
    pub sp: u8,
    pub dt: u8,
    pub st: u8,
    /// Set by DXYN; cleared by the machine when the draw completes.
    pub draw_flag: bool,
    /// CXNN PRNG state (Galois LFSR, mask 0xB4; must start non-zero).
    pub rng: u8,
    /// FX0A latch: key index latched while held; the instruction finishes
    /// when that key is RELEASED (GOAL.md line 44 — a game never sees a
    /// key stuck down). None = no key latched / nothing to finish yet.
    pub fx0a_key: Option<u8>,
    /// Carry-over: a terminal tap is one press + one synthesized release, so a
    /// release that finishes an FX0A also finishes an adjacent FX0A the game
    /// reaches before any new key event (danm8ku's OUCH screen waits
    /// `v0 := key` twice; GOAL line 13 "after a hit it waits for a key"). Set
    /// by a finish, consumed by one carry-over, cleared each `Machine::frame`.
    pub fx0a_release: Option<u8>,
    /// XO-CHIP FN75/FN85 flag registers (V0..VN save/restore; SUPER-CHIP's
    /// FX75/FX85 are the N = E case).
    pub flags: [u8; 16],
    pub settings: Settings,
    /// Bitmask of keys the key-scan opcodes (EX9E, EXA1, FX0A) read this
    /// frame — pressed or not. Cleared by `Machine::frame` before the tick;
    /// the CLI feeds it to `Keys::consume` so a latched press is delivered
    /// exactly when the ROM scans (see keys.rs).
    pub key_reads: u16,
    /// The subset of `key_reads` read as pressed.
    pub key_reads_pressed: u16,
    /// XO-CHIP buzzer: pattern buffer + pitch + playback position (audio.rs).
    pub audio: Audio,
}

impl Default for Cpu {
    fn default() -> Self {
        Cpu::new()
    }
}

impl Cpu {
    pub fn new() -> Cpu {
        Cpu {
            v: [0; 16],
            i: 0,
            pc: ROMSTART,
            stack: vec![0; 16],
            sp: 0,
            dt: 0,
            st: 0,
            draw_flag: false,
            rng: 1,
            fx0a_key: None,
            fx0a_release: None,
            flags: [0; 16],
            settings: Settings::default(),
            key_reads: 0,
            key_reads_pressed: 0,
            audio: Audio::default(),
        }
    }

    /// A taken conditional skip lands past the next instruction — and past
    /// the whole double-wide F000 when that is what follows (XO-
    /// ChipSpecification.md: "The conditional skip instructions 0xEN9E,
    /// 0xENA1, 0x3XNN, 0x4XNN, 0x5XY0 and 0x9XY0 will skip over this
    /// double-wide instruction, rather than skipping halfway through it";
    /// Octo: `pc += (op == 0xF000) ? 4 : 2`).
    fn skip_over(&mut self, mem: &Memory) {
        let wide = mem.read16(self.pc) == 0xF000;
        self.pc = self.pc.wrapping_add(if wide { 4 } else { 2 });
    }

    /// Data/sprite address: the 12-bit mask keeps reads inside the 4 KB
    /// window on CHIP-8/SUPER-CHIP; XO-CHIP's 64 KB space reads them
    /// unmasked (Octo indexes `this.m[i + a]` directly).
    fn wide_addr(&self, offset: u16) -> u16 {
        let addr = self.i.wrapping_add(offset);
        if self.settings.xochip {
            addr
        } else {
            addr & 0x0FFF
        }
    }

    /// GOAL's settings table: in clip mode a sprite's START position wraps
    /// (x mod width, y mod height — 5-quirks' "Should draw at 46,18" for
    /// (110, 50)) and out-of-bounds pixels then clip; wrap mode wraps every
    /// pixel instead, so the start passes through unchanged.
    fn sprite_start(&self, x: usize, y: usize, display: &Display) -> (u16, u16) {
        if self.settings.clip {
            (
                u16::from(self.v[x]) % display.width() as u16,
                u16::from(self.v[y]) % display.height() as u16,
            )
        } else {
            (u16::from(self.v[x]), u16::from(self.v[y]))
        }
    }

    /// Fetch and execute one instruction.
    pub fn step(
        &mut self,
        mem: &mut Memory,
        display: &mut Display,
        keys: &[bool; KEY_COUNT],
    ) -> Result<(), Halt> {
        let opcode = mem.read16(self.pc);
        self.pc = self.pc.wrapping_add(2);
        match opcode {
            0x00E0 => display.clear(),
            0x00FF => display.set_resolution(Resolution::Hires),
            0x00FE => display.set_resolution(Resolution::Lores),
            // SUPER-CHIP scrolls (GOAL line 21): 00CN down N, 00FB right
            // 4, 00FC left 4 — never wrapping, blank edge left behind
            // (SuperChip.md); 8-scrolling measures exactly these distances.
            0x00C0..=0x00CF => display.scroll_down((opcode & 0x000F) as usize),
            // XO-CHIP scroll-up (XO-ChipSpecification.md: "scroll-up n
            // (0x00DN) scroll the contents of the display up by 0-15
            // pixels"): the complement of 00CN, same no-wrap rule.
            0x00D0..=0x00DF => display.scroll_up((opcode & 0x000F) as usize),
            0x00FB => display.scroll_right(4),
            0x00FC => display.scroll_left(4),
            0x00EE => {
                if self.sp == 0 {
                    return Err(Halt::StackUnderflow);
                }
                self.sp -= 1;
                self.pc = self.stack[self.sp as usize];
            }
            _ => {
                let n = opcode & 0x00FF;
                let x = ((opcode >> 8) & 0x000F) as usize;
                let y = ((opcode >> 4) & 0x000F) as usize;
                let nnn = opcode & 0x0FFF;
                match opcode & 0xF000 {
                    0x1000 => self.pc = nnn,
                    0x2000 => {
                        // Stack grows on demand: chip8-doc.md limits calls to 16
                        // only "generally", and supersquare's crash -> restart
                        // cycle genuinely exceeds it (measured peak sp=15, then
                        // StackOverflow on the second crash) while m9.sh requires
                        // the game to survive restarts.
                        if self.sp as usize >= self.stack.len() {
                            self.stack.resize(self.stack.len() * 2, 0);
                        }
                        self.stack[self.sp as usize] = self.pc;
                        self.sp += 1;
                        self.pc = nnn;
                    }
                    0x3000 => {
                        if self.v[x] == n as u8 {
                            self.skip_over(mem);
                        }
                    }
                    0x4000 => {
                        if self.v[x] != n as u8 {
                            self.skip_over(mem);
                        }
                    }
                    0x5000 => match opcode & 0x000F {
                        // 5XY0: skip if VX == VY; the Y nibble is in the low
                        // byte's high half, so test the low NIBBLE (chip8-doc.md).
                        0 => {
                            if self.v[x] == self.v[y] {
                                self.skip_over(mem);
                            }
                        }
                        // XO-CHIP 5XY2 "save vx - vy": an inclusive range of
                        // registers to memory at I, in the order the register
                        // arguments are provided (the spec's in-place reversal:
                        // `load v0 - v3` then `save v3 - v0`); I does not
                        // postincrement (Octo: dist = |x - y|, writing
                        // v[x + z] or v[x - z]).
                        2 => {
                            let dist = x.abs_diff(y);
                            for z in 0..=dist {
                                let src = if x >= y { x - z } else { x + z };
                                mem.write(self.i.wrapping_add(z as u16), self.v[src]);
                            }
                        }
                        // XO-CHIP 5XY3 "load vx - vy": the same range back
                        // into registers, I unchanged.
                        3 => {
                            let dist = x.abs_diff(y);
                            for z in 0..=dist {
                                let dst = if x >= y { x - z } else { x + z };
                                self.v[dst] = mem.read(self.i.wrapping_add(z as u16));
                            }
                        }
                        _ => {}
                    },
                    0x6000 => self.v[x] = n as u8,
                    0x7000 => self.v[x] = self.v[x].wrapping_add(n as u8),
                    0x8000 => match opcode & 0x000F {
                        0x0 => self.v[x] = self.v[y],
                        0x1 => {
                            self.v[x] |= self.v[y];
                            if self.settings.or_mask_vf {
                                self.v[0xF] = 0;
                            }
                        }
                        0x2 => {
                            self.v[x] &= self.v[y];
                            if self.settings.or_mask_vf {
                                self.v[0xF] = 0;
                            }
                        }
                        0x3 => {
                            self.v[x] ^= self.v[y];
                            if self.settings.or_mask_vf {
                                self.v[0xF] = 0;
                            }
                        }
                        // 8XY4/5/6/7/E: read both operands first, write VX,
                        // then VF — when X or Y is F the flag must win over
                        // the arithmetic result (corax+ flags test) and the
                        // flag write must not clobber the other operand.
                        0x4 => {
                            let sum = u16::from(self.v[x]) + u16::from(self.v[y]);
                            self.v[x] = sum as u8;
                            self.v[0xF] = (sum > 0xFF) as u8;
                        }
                        0x5 => {
                            // VX = VX - VY; VF = 0 on underflow else 1 (chip8-doc.md 8XY5).
                            let no_borrow = self.v[x] >= self.v[y];
                            let diff = self.v[x].wrapping_sub(self.v[y]);
                            self.v[x] = diff;
                            self.v[0xF] = no_borrow as u8;
                        }
                        0x6 => {
                            let (src, lsb) = if self.settings.shift_vy {
                                (self.v[y], self.v[y] & 1)
                            } else {
                                (self.v[x], self.v[x] & 1)
                            };
                            self.v[x] = src >> 1;
                            self.v[0xF] = lsb;
                        }
                        0x7 => {
                            // VX = VY - VX; VF = 0 on underflow else 1 (chip8-doc.md 8XY7).
                            let no_borrow = self.v[y] >= self.v[x];
                            let diff = self.v[y].wrapping_sub(self.v[x]);
                            self.v[x] = diff;
                            self.v[0xF] = no_borrow as u8;
                        }
                        0xE => {
                            let (src, msb) = if self.settings.shift_vy {
                                (self.v[y], (self.v[y] >> 7) & 1)
                            } else {
                                (self.v[x], (self.v[x] >> 7) & 1)
                            };
                            self.v[x] = src << 1;
                            self.v[0xF] = msb;
                        }
                        _ => {}
                    },
                    0x9000 => {
                        // 9XY0: skip if VX != VY (low-nibble test, as 5XY0).
                        if (opcode & 0x000F) == 0 && self.v[x] != self.v[y] {
                            self.skip_over(mem);
                        }
                    }
                    0xA000 => self.i = nnn,
                    0xB000 => {
                        self.pc = if self.settings.jump_base {
                            // SUPER-CHIP modern (GOAL: XNN + VX): the
                            // top nibble of NNN selects the register —
                            // 5-quirks' jump test lands B0xE00 (V0=0x98,
                            // VE=0x9C) on 0xE9C, the V5:=1 routine.
                            nnn.wrapping_add(u16::from(self.v[((nnn >> 8) & 0xF) as usize]))
                        } else if self.settings.xochip {
                            // XO-CHIP: the 64 KB space needs no 12-bit mask
                            // (Octo's jump0: pc = nnn + v[0], unmasked).
                            nnn.wrapping_add(u16::from(self.v[0]))
                        } else {
                            // CHIP-8: PC = NNN + V0 (chip8-doc.md BNNN, GOAL
                            // quirk table); the target's top nibble is 0, so
                            // mask to the 12-bit window. danm8ku's enemy jump
                            // table (JP V0,715) needs the base, not V0 alone.
                            (nnn + u16::from(self.v[0])) & 0x0FFF
                        };
                    }
                    0xC000 => {
                        // Deterministic maximal-length Galois LFSR (mask 0xB4,
                        // period 255, seed must be non-zero); CXNN returns
                        // state & NN. Verified for all 255 seeds: the corax+
                        // CX bit-coverage test (both masks, every-other sampling)
                        // passes. An LCG would alternate state parity and fail.
                        self.rng = if self.rng & 1 != 0 {
                            (self.rng >> 1) ^ 0xB4
                        } else {
                            self.rng >> 1
                        };
                        self.v[x] = self.rng & n as u8;
                    }
                    0xD000 => {
                        // DXYN: draw an 8-wide, N-tall sprite from I at (Vx, Vy); VF = collision.
                        // N is the low nibble of the opcode (chip8-doc.md DXYN); N=0 is
                        // undefined in the doc — draw 0 rows, as the Cowgod ref does —
                        // unless SUPER-CHIP sprite16 is on: chip8-doc.md DXY0 says
                        // "show a 16x16 sprite", stored as 32 bytes, each row a left
                        // byte (cols 0..7) followed by a right byte (cols 8..15).
                        // XO-CHIP: with plane 3 selected the sprite is 2N bytes — the
                        // first N to plane 1, the next N to plane 2 (Octo's sprite():
                        // per selected plane, len bytes each) — and VF is set when a
                        // pixel of EITHER plane toggles off.
                        let rows = (opcode & 0x000F) as usize;
                        let (sx, sy) = self.sprite_start(x, y, display);
                        let wrap = !self.settings.clip;
                        let mut collision = false;
                        if rows == 0 && self.settings.sprite16 {
                            // 32 bytes per selected plane (16 rows x left+right).
                            let mut data = [0u8; 64];
                            let n = 32 * display.selected_layers();
                            for (k, byte) in data.iter_mut().enumerate().take(n) {
                                *byte = mem.read(self.wide_addr(k as u16));
                            }
                            // Draw each row as two 8-wide halves from the
                            // sprite's (already start-wrapped) origin; the
                            // right half is an offset, so it must not be
                            // wrapped a second time — the draw clips it.
                            for p in 0..2 {
                                if !display.plane_selected(p) {
                                    continue;
                                }
                                for i in 0..16usize {
                                    let base = p * 32 + i * 2;
                                    collision |= display.draw_sprite_plane(
                                        p,
                                        sx,
                                        sy + i as u16,
                                        &data[base..base + 1],
                                        wrap,
                                    );
                                    collision |= display.draw_sprite_plane(
                                        p,
                                        sx + 8,
                                        sy + i as u16,
                                        &data[base + 1..base + 2],
                                        wrap,
                                    );
                                }
                            }
                        } else {
                            let mut data = [0u8; 30]; // 15 rows x 2 planes max
                            let n = rows * display.selected_layers();
                            for (k, byte) in data.iter_mut().enumerate().take(n) {
                                *byte = mem.read(self.wide_addr(k as u16));
                            }
                            collision = display.draw_sprite(sx, sy, &data, rows, wrap);
                        }
                        self.v[0xF] = collision as u8;
                        self.draw_flag = true;
                    }
                    0xE000 if n == 0x9E || n == 0xA1 => {
                        let idx = self.v[x] as usize & 0x0F;
                        self.key_reads |= 1 << idx;
                        if keys[idx] {
                            self.key_reads_pressed |= 1 << idx;
                        }
                        if (n == 0x9E && keys[idx]) || (n == 0xA1 && !keys[idx]) {
                            self.skip_over(mem);
                        }
                    }
                    0xE000 => {}
                    0xF000 => match n {
                        // XO-CHIP F000 "i := long NNNN": a 16-bit address —
                        // the 12-bit ANNN cannot reach the 64 KB space; the
                        // operand bytes follow the opcode (Octo:
                        // `i = (m[pc] << 8 | m[pc+1]) & 0xFFFF; pc += 2`).
                        0x00 => {
                            self.i = mem.read16(self.pc);
                            self.pc = self.pc.wrapping_add(2);
                        }
                        // XO-CHIP FN01 "plane n" (0x00F1 + n << 8, Octo:
                        // `plane = x & 3`): select which drawing planes the
                        // clear/sprite/scroll instructions act on.
                        0x01 => display.set_plane((x as u8) & 0x3),
                        // XO-CHIP F002 "audio": copy 16 bytes at I into the
                        // pattern buffer (a copy — later memory writes do not
                        // change it; Octo: `audio = m.read(i, 16)`).
                        0x02 => {
                            for j in 0..16 {
                                self.audio.pattern[j] = mem.read(self.i.wrapping_add(j as u16));
                            }
                        }
                        0x07 => self.v[x] = self.dt,
                        // XO-CHIP FX3A "pitch := vx": the pattern-buffer
                        // playback rate becomes 4000*2^((vx-64)/48) Hz.
                        0x3A => self.audio.pitch = self.v[x],
                        0x0A => {
                            // Wait for a key, finishing on RELEASE (GOAL line
                            // 44): latch the first held key, stall (re-execute)
                            // while any key stays held, finish with the latched
                            // index once every key is released. A terminal tap
                            // is one press + one synthesized release, so that
                            // release also finishes an adjacent FX0A the game
                            // reaches before any new key event (GOAL line 13;
                            // danm8ku's OUCH waits `v0 := key` twice) — one
                            // carry-over per release, cleared each frame.
                            match keys.iter().position(|&p| p) {
                                Some(idx) => {
                                    // The scan reads the whole keypad: record
                                    // every held key as read-pressed.
                                    for (k, &p) in keys.iter().enumerate() {
                                        if p {
                                            self.key_reads |= 1 << k;
                                            self.key_reads_pressed |= 1 << k;
                                        }
                                    }
                                    if self.fx0a_key.is_none() {
                                        self.fx0a_key = Some(idx as u8);
                                    }
                                    self.pc = self.pc.wrapping_sub(2);
                                }
                                None => match self.fx0a_key {
                                    Some(idx) => {
                                        self.v[x] = idx;
                                        self.fx0a_key = None;
                                        self.fx0a_release = Some(idx);
                                    }
                                    None => match self.fx0a_release {
                                        Some(k) => {
                                            self.v[x] = k;
                                            self.fx0a_release = None;
                                        }
                                        None => self.pc = self.pc.wrapping_sub(2),
                                    },
                                },
                            }
                        }
                        0x15 => self.dt = self.v[x],
                        0x18 => {
                            self.st = self.v[x];
                            // the buzzer timer set directly to 0 resets the
                            // playback position (spec, "Audio"); setting it
                            // above zero does not.
                            if self.st == 0 {
                                self.audio.reset();
                            }
                        }
                        0x1E => self.i = self.i.wrapping_add(u16::from(self.v[x])),
                        0x29 => self.i = crate::memory::FONTSTART + 5 * u16::from(self.v[x] & 0x0F),
                        0x33 => {
                            let value = self.v[x];
                            mem.write(self.i, value / 100);
                            mem.write(self.i.wrapping_add(1), value / 10 % 10);
                            mem.write(self.i.wrapping_add(2), value % 10);
                        }
                        0x55 => {
                            for reg in 0..=x {
                                mem.write(self.i.wrapping_add(reg as u16), self.v[reg]);
                            }
                            if !self.settings.load_store_i {
                                self.i = self.i.wrapping_add(x as u16 + 1);
                            }
                        }
                        0x65 => {
                            for reg in 0..=x {
                                self.v[reg] = mem.read(self.i.wrapping_add(reg as u16));
                            }
                            if !self.settings.load_store_i {
                                self.i = self.i.wrapping_add(x as u16 + 1);
                            }
                        }
                        // XO-CHIP FN75/FN85 "saveflags vx"/"loadflags vx":
                        // SUPER-CHIP's FX75/FX85 flag registers generalized
                        // to V0..VN (XO-ChipSpecification.md; Octo:
                        // `for z = 0..x: flags[z] = v[z]` / the reverse).
                        0x75 => {
                            for reg in 0..=x {
                                self.flags[reg] = self.v[reg];
                            }
                        }
                        0x85 => {
                            for reg in 0..=x {
                                self.v[reg] = self.flags[reg];
                            }
                        }
                        _ => {}
                    },
                    _ => {} // Unknown opcode: no-op (skeleton).
                }
            }
        }
        Ok(())
    }
}
