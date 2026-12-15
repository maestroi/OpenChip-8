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
    /// XO-CHIP (Octo's extension). M1 (walking skeleton): the platform is
    /// accepted and mapped end to end — GOAL line 27's unknown-ROM profile
    /// (1000 instr/frame, grey palette, XO-CHIP quirk set). The instruction
    /// set itself (planes, FN75/FN85, FN01, 5XY2/5XY3, 00DN, F000) lands in
    /// M2.
    Xochip,
}

/// Where the TUI status line's `score: N` comes from (PLAN item 12 gave
/// Super Square its crash-screen score; the Br8kout fix item gave Br8kout
/// its play-phase score after the M13 release play found no digit anywhere).
#[derive(Debug, Clone, Copy)]
pub enum ScoreSource {
    /// The ROM keeps the score in a RAM byte (Super Square's `: score` at
    /// 0x252); its own drawScore FX30 glyphs never reach the pane as text.
    RomByte(u16),
    /// The ROM keeps no score byte at all — Br8kout's full 199-byte
    /// disassembly has no RAM store and no counter — so the TUI derives a
    /// live score from the brick field's own pixels: how many of the ROM's
    /// 294 brick pixels (drawWalls @0x211: 7 rows y=2,4,..,14 x 7 six-pixel
    /// dashes x=5,13,..,53) the ball's XOR has currently erased. GOAL M7's
    /// "score changes": each ball hit toggles one pixel, so the number is
    /// live and grounded in the real game state, never a constant.
    BricksErased,
}

#[derive(Debug, Clone, Copy)]
pub struct Profile {
    pub platform: Platform,
    /// Instructions executed per 60 Hz frame.
    pub instrs_per_frame: u16,
    /// One-line how-to for the TUI status line (GOAL: the status shows the
    /// game's keys); the keypad map itself is the shared COSMAC one.
    pub keys: &'static str,
    /// Score source for the TUI status line; `None` = the ROM keeps no
    /// score the status line can show.
    pub score: Option<ScoreSource>,
    /// Quirk settings for this ROM's machine.
    pub settings: Settings,
    /// The ROM's rendering palette (programs.json colours); `None` = the
    /// platform default (white on black; GOAL line 27's greys for unknown
    /// XO-CHIP ROMs).
    pub colors: Option<Colors>,
}

/// A ROM's rendering palette (GOAL line 25 / programs.json: background, the
/// two plane fills and the both-planes blend).
#[derive(Debug, Clone, Copy)]
pub struct Colors {
    /// Where both planes are blank.
    pub bg: [u8; 3],
    /// Plane 1 pixels.
    pub fill: [u8; 3],
    /// Plane 2 pixels.
    pub fill2: [u8; 3],
    /// Pixels lit on both planes.
    pub blend: [u8; 3],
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
        "xochip" => Ok(Platform::Xochip),
        other => Err(format!(
            "unknown platform {other:?}: expected chip8, schip or xochip"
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
        // XO-CHIP (GOAL line 23, what 5-quirks.8o expects when `3` is
        // picked): 8XY6/8XYE shift VY into VX; everything else the default
        // quirk set — VF left alone, I advances, sprites do not wait for the
        // frame, edge sprites wrap, BNNN = NNN + V0. Plus the 16-bit
        // addressing the 64 KB Extended Memory needs.
        Platform::Xochip => Settings {
            shift_vy: true,
            xochip: true,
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
            // loadStoreQuirks is a per-ROM option the platform table does not
            // cover for XO-CHIP ROMs (programs.json lists it per-ROM even on
            // xochip; skyward carries true = FX55/FX65 leave I unchanged), so
            // under the XO-CHIP override — like sprite16 — it survives: an
            // explicit `--platform xochip` must not blank a game's I-based
            // data access. chickenScratch's 0 equals the XO-CHIP default, so
            // nothing changes there. The chip8/schip tables DO cover the
            // quirk, so those overrides still take the platform's set.
            let rom_load_store_i = profile.settings.load_store_i;
            profile.platform = p;
            profile.settings = Settings {
                sprite16,
                load_store_i: if p == Platform::Xochip {
                    rom_load_store_i
                } else {
                    platform_settings(p).load_store_i
                },
                ..platform_settings(p)
            };
            if p == Platform::Xochip {
                // GOAL line 27: unknown XO-CHIP ROMs run at 1000 instructions
                // per frame (the `--platform xochip` rate, not the per-ROM
                // default's).
                profile.instrs_per_frame = 1000;
            }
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
            score: Some(ScoreSource::BricksErased),
            settings: Settings {
                shift_vy: true,
                ..Settings::default()
            },
            colors: None,
        },
        // The keypad test ROM draws its menu in ~420 instructions and then scans
        // keys forever; at the 15/frame default the scan would not start until
        // frame 28. 60 instr/frame finishes the menu by frame 7, leaving margin
        // for early key samples (checks/m4.sh samples at frame 10).
        "6-keypad.ch8" => Profile {
            platform: Platform::Chip8,
            instrs_per_frame: 60,
            keys: "any key",
            score: None,
            settings: Settings::default(),
            colors: None,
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
            score: None,
            settings: Settings {
                shift_vy: true,
                ..Settings::default()
            },
            colors: None,
        },
        // Super Square (GOAL: SUPER-CHIP, programs.json tickrate 500):
        // "Key 5 starts it. Keys 7 and 9 are your only controls" = W/A/D.
        // The ROM switches to hires itself with 00FF at start. shiftQuirks
        // false = shift VY into VX; the rest is GOAL's archive options.
        // No timer_div: GOAL line 39 — "Timers (delay, sound) tick at 60 Hz"
        // — the hardware once-per-frame delay-timer tick. The ROM paces its
        // whole game loop off that timer (sync waits dt == 0, resets
        // delayAmount), so any division of the tick divides the entire game:
        // the old timer_div 5 made the square/blocks crawl at 1/5 speed in
        // the TUI (PLAN T1, checks/t1.sh — measured 0.25x the GOAL rate).
        // Consequence, documented: at the faithful rate the unsteered
        // top-block collision ends the game at frame ~209 (~3.5 s) and no
        // RNG seed survives past frame 239 (supersquare_alive.rs header),
        // so checks/fixsq.sh's 4 s/12 s unsteered liveness and
        // fixsq-steer-dot's f299 dot cannot hold at GOAL rate — a
        // documented contradiction (t1 green <-> div=1 <-> faithful death
        // before 4 s); supersquare_alive.rs pins div=5 on its OWN machine
        // and stays green.
        "supersquare.ch8" => Profile {
            platform: Platform::Schip,
            instrs_per_frame: 500,
            keys: "W/A/D steer",
            // ROM `: score` data byte: reset stores 255 there (`A252 60FF
            // F055`), makePattern adds 1 per spawn, drawScore BCDs it —
            // 0 at the first crash (255 + 1 wraps; death screen "000").
            score: Some(ScoreSource::RomByte(0x252)),
            settings: Settings {
                shift_vy: true,
                ..Settings::default()
            },
            colors: None,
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
            score: None,
            settings: Settings {
                shift_vy: true,
                clip: true,
                // The player/key/chest/game-over sprites are drawn with DXY0
                // (binding.8o draw_player/get_player_sprite); without the
                // SCHIP 16x16 DXY0 they would be invisible.
                sprite16: true,
                ..Settings::default()
            },
            colors: None,
        },
        // Chicken Scratch (GOAL line 25 / programs.json "chickenScratch"):
        // XO-CHIP, tickrate 500 instructions per frame, every quirk 0 = the
        // XO-CHIP behaviour set (platform_settings(Xochip): shift VY into VX,
        // VF left alone, I advances, no draw wait, wrap, BNNN = NNN + V0,
        // 16-bit addressing); colours background #D5A08C, fill #7C4300,
        // fill 2 #FD8100, blend #FD8100. "Key 6 starts it. Keys 5 7 8 9 move
        // the chicken" = E / W A S D on the COSMAC map.
        "chickenScratch.ch8" => Profile {
            platform: Platform::Xochip,
            instrs_per_frame: 500,
            keys: "E/6 start, WASD move",
            score: None,
            settings: platform_settings(Platform::Xochip),
            colors: Some(Colors {
                bg: [0xD5, 0xA0, 0x8C],
                fill: [0x7C, 0x43, 0x00],
                fill2: [0xFD, 0x81, 0x00],
                blend: [0xFD, 0x81, 0x00],
            }),
        },
        // Skyward (M5 / programs.json "skyward"): XO-CHIP, tickrate 1000
        // instructions per frame, loadStoreQuirks TRUE = FX55/FX65 leave I
        // unchanged (the one quirk that differs from the XO-CHIP platform
        // default), every other quirk off (shift VY into VX, VF left alone,
        // no draw wait, wrap, BNNN = NNN + V0); colours background #121212,
        // fill #4B636F, fill 2 #AF2D3D, blend #AF2D3D. "Key 1 starts it.
        // Keys 5 7 8 9 move the climber" = 1 / W A S D on the COSMAC map.
        // The status line spells the start key out ("press 1 to start"):
        // the title is ROM pixels, so the help line is the ASCII prompt.
        "skyward.ch8" => Profile {
            platform: Platform::Xochip,
            instrs_per_frame: 1000,
            keys: "press 1 to start, WASD move",
            score: None,
            settings: Settings {
                load_store_i: true,
                ..platform_settings(Platform::Xochip)
            },
            colors: Some(Colors {
                bg: [0x12, 0x12, 0x12],
                fill: [0x4B, 0x63, 0x6F],
                fill2: [0xAF, 0x2D, 0x3D],
                blend: [0xAF, 0x2D, 0x3D],
            }),
        },
        _ => Profile {
            platform: Platform::Chip8,
            instrs_per_frame: 15,
            keys: "123C/456D/789E/A0BF",
            score: None,
            settings: Settings::default(),
            colors: None,
        },
    }
}
