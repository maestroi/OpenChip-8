//! chip8-cli: terminal UI and headless mode over chip8-core.

pub mod headless;
pub mod profile;
pub mod tui;

pub use headless::run_headless;
pub use tui::run_tui;
