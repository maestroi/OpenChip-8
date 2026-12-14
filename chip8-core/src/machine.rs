//! Machine: owns memory, cpu, display and keys; `frame()` runs one 60 Hz tick.

use crate::cpu::{Cpu, Halt, Settings};
use crate::display::{Display, Resolution};
use crate::keys::KEY_COUNT;
use crate::memory::{Memory, RomError};

pub struct Machine {
    pub mem: Memory,
    pub cpu: Cpu,
    display: Display,
    /// Instructions executed per frame (tickrate); GOAL default is 15 for unknown ROMs.
    tickrate: u16,
}

impl Machine {
    pub fn new(rom: &[u8], settings: Settings) -> Result<Machine, RomError> {
        Ok(Machine {
            mem: Memory::new(rom)?,
            cpu: Cpu {
                settings,
                ..Cpu::new()
            },
            display: Display::new(Resolution::Lores),
            tickrate: 15,
        })
    }

    pub fn set_tickrate(&mut self, instructions_per_frame: u16) {
        self.tickrate = instructions_per_frame.max(1);
    }

    pub fn display(&self) -> &Display {
        &self.display
    }

    /// One 60 Hz frame: `tickrate` instructions, timers decremented once.
    /// With `draw_wait` (GOAL's quirk table: CHIP-8 "drawing a sprite waits
    /// for the next 60 Hz frame, at most 60 sprites a second"; silicon8's
    /// WaitForInt), a draw ends the frame: DXYN sets `draw_flag`, the flag is
    /// consumed here whatever the quirk, and the frame's remaining instruction
    /// budget is dropped — one sprite per frame, timer ticking once between
    /// draws.
    pub fn frame(&mut self, keys: &[bool; KEY_COUNT]) -> Result<(), Halt> {
        // FX0A carry-over lives only within the frame of the release that
        // finished a wait (cpu.fx0a_release); clear it so a later wait never
        // finishes from a stale release.
        self.cpu.fx0a_release = None;
        for _ in 0..self.tickrate {
            self.cpu.step(&mut self.mem, &mut self.display, keys)?;
            if self.cpu.draw_flag {
                self.cpu.draw_flag = false;
                if self.cpu.settings.draw_wait {
                    break;
                }
            }
        }
        self.cpu.dt = self.cpu.dt.saturating_sub(1);
        if self.cpu.st > 0 {
            self.cpu.st -= 1;
        }
        Ok(())
    }
}
