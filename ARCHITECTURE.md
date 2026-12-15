# Architecture — chip8-cli (CHIP-8 / SUPER-CHIP terminal emulator)

Cargo workspace with two crates (chip8-core + chip8-cli); the structure below is what is built.

## Crates and modules
- `chip8-core` (no I/O, std only): `cpu.rs` (registers/PC/timers, decode+execute, per-ROM `Settings` quirks table); `audio.rs` (XO-CHIP buzzer: 16-byte pattern buffer, pitch register, playback position; `playback_rate()` = 4000·2^((pitch−64)/48) Hz, 1-bit samples, position resets only when the sound timer reaches/is set to 0); `memory.rs` (4K RAM, ROM at 0x200, fonts); `display.rs` (framebuffer 64x32/128x64, sprite draw wrap vs clip, scroll, resolution switch); `keys.rs` (16 keys, press/release + ~150 ms auto-release for SSH); `machine.rs` (owns the rest: `step()`, 60 Hz `frame()` tick; `--wav` sample collection via `set_audio_capture`/`take_audio`).
- `chip8-cli` (depends on chip8-core; may use crossterm): `main.rs` (args: `--headless --frames N --screenshot [--wav] [--keys] [--platform] [--speed] ROM`, errors → exit 1); `headless.rs` (run frames, scripted keys, write PPM + 16-bit mono WAV — a few lines of std); `tui.rs` (ROM list, half-block game view + status line, terminal save/restore); `profile.rs` (per-ROM platform/tickrate/quirk defaults).

## Interfaces
```rust
// chip8-core
pub struct Settings { /* 6 quirk flags: shift_vy, load_store_i, draw_wait, clip, or_mask_vf, jump_base */ }
impl Machine {
    pub fn new(rom: &[u8], settings: Settings) -> Result<Machine, RomError>;
    pub fn frame(&mut self, keys: &[bool; 16]) -> Result<(), Halt>; // tickrate worth of instructions, timers at 60 Hz
    pub fn display(&self) -> &Display; // pixels + Resolution
    pub fn set_audio_capture(&mut self, on: bool); // --wav: collect buzzer samples
    pub fn take_audio(&mut self) -> Vec<i16>; // drain them
}
// chip8-cli
fn run_headless(rom: &Path, frames: u32, keys_file: Option<&Path>, screenshot: Option<&Path>, platform: Option<profile::Platform>, wav: Option<&Path>) -> Result<(), String>;
fn run_tui(rom: Option<&Path>) -> Result<(), String>;
// profile.rs: for_rom (per-ROM defaults) + for_rom_override (CLI --platform
// wins: GOAL platform table's quirk set, per-ROM sprite16 kept) + platform_from_name.
```

## Dependency rule
`chip8-cli` → `chip8-core` only; core never sees terminal, files, or ROM paths.

## Tests, checks, reference data
- Unit tests inline in `chip8-core/src`; integration tests in `chip8-cli/tests/` driving headless mode over `roms/`.
- Gate: `./verify.sh` (fmt, clippy -D warnings, tests) = CI + release workflow steps.
- Reference data: ROMs in `roms/` (provenance `roms/LICENSES.md`); expected screens are remote URLs in REFERENCES.md; `checks/` for scripted checks; nothing committed under `target/`.