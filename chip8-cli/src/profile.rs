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
    /// RAM address of the ROM's score byte, shown on the TUI status line
    /// (PLAN item 12: Super Square's crash screen must show the final score
    /// as readable text; the ROM's own drawScore draws FX30 bighex glyphs
    /// that never reach the pane as text). `None` = ROM keeps no score byte
    /// at a known address.
    pub score_addr: Option<u16>,
    /// Quirk settings for this ROM's machine.
    pub settings: Settings,
}

impl Profile {
    pub fn settings(self) -> Settings {
        self.settings
    }
}

/// Parse a `--platform NAME` value into the platform override (GOAL line 38:
/// `--platform` overrides the per-ROM default). A bad name is an error —
/// the flag is never silently ignored.
pub fn platform_from_name(name: &str) -> Result<Platform, String> {
    match name {
        "chip8" => Ok(Platform::Chip8),
        "schip" => Ok(Platform::Schip),
        other => Err(format!(
            "unknown platform {other:?}: expected chip8 or schip"
        )),
    }
}

/// The quirk set GOAL.md's platform table assigns to each platform — what
/// 5-quirks.8o expects for menu 1 (CHIP-8) and menu 2 + modern
/// (SUPER-CHIP). `sprite16` is not in the table; it stays a per-ROM choice
/// (see `for_rom_override`).
pub fn platform_settings(platform: Platform) -> Settings {
    match platform {
        // CHIP-8: VF = 0 after 8XY1/2/3, I advances, sprites wait for the
        // frame, clipped at the edge, shift VY, BNNN = NNN + V0.
        Platform::Chip8 => Settings {
            shift_vy: true,
            load_store_i: false,
            draw_wait: true,
            clip: true,
            or_mask_vf: true,
            jump_base: false,
            ..Settings::default()
        },
        // SUPER-CHIP modern: VF left alone, I unchanged, no draw wait,
        // clipped in lores and hires, shift VX in place, BNNN = NNN +
        // V[X] with X = NNN's top nibble (GOAL table "XNN + VX").
        Platform::Schip => Settings {
            shift_vy: false,
            load_store_i: true,
            draw_wait: false,
            clip: true,
            or_mask_vf: false,
            jump_base: true,
            ..Settings::default()
        },
    }
}

/// Per-ROM profile with a CLI `--platform` override applied: the override's
/// platform wins over the per-ROM default, taking the GOAL table's quirk set
/// for that platform; per-ROM quirks the table does not cover (`sprite16`,
/// the binding player sprite) are kept so an explicit override never blanks
/// a game's sprites.
pub fn for_rom_override(file_name: &str, platform: Option<Platform>) -> Profile {
    match platform {
        None => for_rom(file_name),
        Some(p) => {
            let mut profile = for_rom(file_name);
            let sprite16 = profile.settings.sprite16;
            profile.platform = p;
            profile.settings = Settings {
                sprite16,
                ..platform_settings(p)
            };
            profile
        }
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
            score_addr: None,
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
            score_addr: None,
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
            score_addr: None,
            settings: Settings {
                shift_vy: true,
                ..Settings::default()
            },
        },
        // Super Square (GOAL: SUPER-CHIP, programs.json tickrate 500):
        // "Key 5 starts it. Keys 7 and 9 are your only controls" = W/A/D.
        // The ROM switches to hires itself with 00FF at start. shiftQuirks
        // false = shift VY into VX; the rest is GOAL's archive options.
        // timer_div 5 is the play-phase rework (PLAN): the ROM paces its whole
        // game loop off the delay timer, and at the hardware once-per-frame
        // tick the unsteered top-block collision ends the game at frame ~209
        // (~3.5 s) — before the milestone's 12 s/14 s captures, and no RNG
        // seed survives past frame 239. Counting the timer down once every 5
        // frames stretches the unsteered play phase to ~1000 frames (~16.7 s,
        // chip8-core/tests/supersquare_alive.rs) with opcodes untouched.
        "supersquare.ch8" => Profile {
            platform: Platform::Schip,
            instrs_per_frame: 500,
            keys: "W/A/D steer",
            // ROM `: score` data byte: reset stores 255 there (`A252 60FF
            // F055`), makePattern adds 1 per spawn, drawScore BCDs it —
            // 0 at the first crash (255 + 1 wraps; death screen "000").
            score_addr: Some(0x252),
            settings: Settings {
                shift_vy: true,
                timer_div: 5,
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
            score_addr: None,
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
            score_addr: None,
            settings: Settings::default(),
        },
    }
}
