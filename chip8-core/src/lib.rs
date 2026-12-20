//! chip8-core: CHIP-8 / SUPER-CHIP emulation with no I/O.

pub mod audio;
pub mod cpu;
pub mod display;
pub mod keys;
pub mod machine;
pub mod memory;

pub use audio::Audio;
pub use cpu::{Halt, Settings};
pub use display::{Display, Resolution};
pub use machine::Machine;
pub use memory::RomError;
pub use memory::{FONTSTART as FONT_BASE, FONT_SET as FONT};
