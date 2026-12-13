//! Per-ROM platform and tickrate defaults (GOAL: unknown ROMs are CHIP-8 at 15 instr/frame).

use chip8_core::Settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Chip8,
    Schip,
}

#[derive(Debug, Clone, Copy)]
pub struct Profile {
    pub platform: Platform,
    /// Instructions executed per 60 Hz frame.
    pub instrs_per_frame: u16,
}

impl Profile {
    pub fn settings(self) -> Settings {
        // Skeleton defaults: classic CHIP-8 quirks off; SUPER-CHIP work lands in M5/M6.
        let _ = self.platform;
        Settings::default()
    }
}

/// Known-ROM defaults; everything else is CHIP-8 at 15 instructions per frame (GOAL.md).
pub fn for_rom(file_name: &str) -> Profile {
    match file_name {
        // Br8kout runs at 7 instructions per frame (PLAN M7: "the right speed").
        "br8kout.ch8" => Profile {
            platform: Platform::Chip8,
            instrs_per_frame: 7,
        },
        _ => Profile {
            platform: Platform::Chip8,
            instrs_per_frame: 15,
        },
    }
}
