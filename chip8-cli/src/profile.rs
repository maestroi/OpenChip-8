//! Per-ROM platform, tickrate and quirk defaults.
//! GOAL: unknown ROMs are CHIP-8 at 15 instr/frame; shipped chip8Archive games
//! carry their own options in programs.json (GOAL's quirk table maps them onto
//! Settings: shiftQuirks false = shift VY into VX, loadStoreQuirks false = I
//! advances, clipQuirks false = sprites wrap).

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
    /// One-line how-to for the TUI status line (GOAL: the status shows the
    /// game's keys); the keypad map itself is the shared COSMAC one.
    pub keys: &'static str,
    /// Quirk settings for this ROM's machine.
    pub settings: Settings,
}

impl Profile {
    pub fn settings(self) -> Settings {
        self.settings
    }
}

/// Known-ROM defaults; everything else is CHIP-8 at 15 instructions per frame (GOAL.md).
pub fn for_rom(file_name: &str) -> Profile {
    match file_name {
        // Br8kout runs at 7 instructions per frame (PLAN M7: "the right speed")
        // with GOAL's br8kout options: shift VY, I advances (load_store_i
        // false, the default), sprites wrap (clip false, the default).
        "br8kout.ch8" => Profile {
            platform: Platform::Chip8,
            instrs_per_frame: 7,
            keys: "A/D paddle",
            settings: Settings {
                shift_vy: true,
                ..Settings::default()
            },
        },
        // The keypad test ROM draws its menu in ~420 instructions and then scans
        // keys forever; at the 15/frame default the scan would not start until
        // frame 28. 60 instr/frame finishes the menu by frame 7, leaving margin
        // for early key samples (checks/m4.sh samples at frame 10).
        "6-keypad.ch8" => Profile {
            platform: Platform::Chip8,
            instrs_per_frame: 60,
            keys: "any key",
            settings: Settings::default(),
        },
        // Danm8ku runs at programs.json's tickrate (GOAL.md: "1000
        // instructions per frame"); its main loop scans two 32-slot bullet
        // areas per iteration, so ~1000 instr/frame is one game step per 60 Hz
        // frame. shiftQuirks false = shift VY into VX; the rest of Settings::
        // default() is GOAL line 33's archive options (I advances, wrap,
        // BNNN+V0, no draw wait, VF left alone).
        "danm8ku.ch8" => Profile {
            platform: Platform::Chip8,
            instrs_per_frame: 1000,
            keys: "W/A/S/D ship",
            settings: Settings {
                shift_vy: true,
                ..Settings::default()
            },
        },
        // Super Square (GOAL: SUPER-CHIP, programs.json tickrate 500):
        // "Key 5 starts it. Keys 7 and 9 are your only controls" = W/A/D.
        // The ROM switches to hires itself with 00FF at start. shiftQuirks
        // false = shift VY into VX; the rest is GOAL's archive options.
        "supersquare.ch8" => Profile {
            platform: Platform::Schip,
            instrs_per_frame: 500,
            keys: "W/A/D steer",
            settings: Settings {
                shift_vy: true,
                ..Settings::default()
            },
        },
        // The Binding of COSMAC (GOAL.md line 37 / programs.json "binding"):
        // SUPER-CHIP, 1000 instructions per frame, shiftQuirks false = shift
        // VY into VX, loadStoreQuirks false = I advances, clipQuirks TRUE =
        // sprites clip at the edges (unlike the other three games, which
        // wrap), jumpQuirks false = BNNN jumps to NNN + V0.
        "binding.ch8" => Profile {
            platform: Platform::Schip,
            instrs_per_frame: 1000,
            keys: "W/A/S/D move, F fire",
            settings: Settings {
                shift_vy: true,
                clip: true,
                // The player/key/chest/game-over sprites are drawn with DXY0
                // (binding.8o draw_player/get_player_sprite); without the
                // SCHIP 16x16 DXY0 they would be invisible.
                sprite16: true,
                ..Settings::default()
            },
        },
        _ => Profile {
            platform: Platform::Chip8,
            instrs_per_frame: 15,
            keys: "123C/456D/789E/A0BF",
            settings: Settings::default(),
        },
    }
}
