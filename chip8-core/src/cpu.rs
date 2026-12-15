//! CPU: V registers, I, PC, stack, timers; decode + execute of the base CHIP-8 instruction set.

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
    pub settings: Settings,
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
            settings: Settings::default(),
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
                            self.pc = self.pc.wrapping_add(2);
                        }
                    }
                    0x4000 => {
                        if self.v[x] != n as u8 {
                            self.pc = self.pc.wrapping_add(2);
                        }
                    }
                    0x5000 => {
                        // 5XY0: skip if VX == VY; the Y nibble is in the low
                        // byte's high half, so test the low NIBBLE (chip8-doc.md).
                        if (opcode & 0x000F) == 0 && self.v[x] == self.v[y] {
                            self.pc = self.pc.wrapping_add(2);
                        }
                    }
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
                            self.pc = self.pc.wrapping_add(2);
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
                        let rows = (opcode & 0x000F) as usize;
                        let mut collision = false;
                        if rows == 0 && self.settings.sprite16 {
                            let mut data = [0u8; 32];
                            for (row, byte) in data.iter_mut().enumerate() {
                                *byte = mem.read(self.i.wrapping_add(row as u16) & 0x0FFF);
                            }
                            // Draw each row as two 8-wide halves from the
                            // sprite's (already start-wrapped) origin; the
                            // right half is an offset, so it must not be
                            // wrapped a second time — draw_sprite clips it.
                            let (sx, sy) = self.sprite_start(x, y, display);
                            for i in 0..16usize {
                                collision |= display.draw_sprite(
                                    sx,
                                    sy + i as u16,
                                    &data[i * 2..i * 2 + 1],
                                    !self.settings.clip,
                                );
                                collision |= display.draw_sprite(
                                    sx + 8,
                                    sy + i as u16,
                                    &data[i * 2 + 1..i * 2 + 2],
                                    !self.settings.clip,
                                );
                            }
                        } else {
                            let mut sprite = [0u8; 16];
                            for (row, byte) in sprite.iter_mut().take(rows).enumerate() {
                                *byte = mem.read(self.i.wrapping_add(row as u16) & 0x0FFF);
                            }
                            let (sx, sy) = self.sprite_start(x, y, display);
                            collision =
                                display.draw_sprite(sx, sy, &sprite[..rows], !self.settings.clip);
                        }
                        self.v[0xF] = collision as u8;
                        self.draw_flag = true;
                    }
                    0xE000 => match n {
                        0x9E if keys[self.v[x] as usize & 0x0F] => {
                            self.pc = self.pc.wrapping_add(2);
                        }
                        0xA1 if !keys[self.v[x] as usize & 0x0F] => {
                            self.pc = self.pc.wrapping_add(2);
                        }
                        _ => {}
                    },
                    0xF000 => match n {
                        0x07 => self.v[x] = self.dt,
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
                        0x18 => self.st = self.v[x],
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
                        _ => {}
                    },
                    _ => {} // Unknown opcode: no-op (skeleton).
                }
            }
        }
        Ok(())
    }
}
