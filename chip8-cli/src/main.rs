//! chip8-cli entry point: argument parsing, --help, exit codes.

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "\
chip8-cli - CHIP-8 / SUPER-CHIP terminal emulator

USAGE:
    chip8-cli                       no arguments: the full-screen ROM list
    chip8-cli [OPTIONS] <rom.ch8>
    chip8-cli --headless --frames N [--screenshot out.ppm] <rom.ch8>

OPTIONS:
    --headless              run without a terminal; write --screenshot and exit
    --frames N              frames (60 Hz ticks) to run headless [default: 60]
    --screenshot PATH       write the final framebuffer as a P6 PPM
    --wav PATH              write the buzzer's output as a 16-bit mono WAV
    --platform NAME         chip8 | schip | xochip (default: per-ROM profile)
    --keys PATH             scripted key file: one '<frame> <key> press|release' per line
    -h, --help              print this help

KEYPAD (COSMAC VIP map, hex 1..F):
    1 2 3 4
    Q W E R
    A S D F
    Z X C V
    = hex  1 2 3 C
           4 5 6 D
           7 8 9 E
           A 0 B F

Esc returns to the ROM list; Esc in the list (or q) quits the TUI.
";

struct Args {
    rom: Option<PathBuf>,
    headless: bool,
    frames: u32,
    screenshot: Option<PathBuf>,
    wav: Option<PathBuf>,
    keys: Option<PathBuf>,
    platform: Option<String>,
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut out = Args {
        rom: None,
        headless: false,
        frames: 60,
        screenshot: None,
        wav: None,
        keys: None,
        platform: None,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let mut value = |name: &str| -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match arg {
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "--headless" => out.headless = true,
            "--frames" => {
                out.frames = value("--frames")?
                    .parse()
                    .map_err(|_| "--frames needs a number")?
            }
            "--screenshot" => out.screenshot = Some(value("--screenshot")?.into()),
            "--wav" => out.wav = Some(value("--wav")?.into()),
            "--keys" => out.keys = Some(value("--keys")?.into()),
            "--platform" => out.platform = Some(value("--platform")?),
            other => {
                if other.starts_with('-') {
                    return Err(format!("unknown option {other}"));
                }
                if out.rom.is_some() {
                    return Err("only one ROM please".to_string());
                }
                out.rom = Some(other.into());
            }
        }
        i += 1;
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(r) = &args.rom {
        if !r.is_file() {
            eprintln!("error: rom not found: {}", r.display());
            return ExitCode::FAILURE;
        }
    }
    // --platform is a validated override: a bad name errors here, it is
    // never silently ignored (GOAL line 38).
    let platform = match args.platform.as_deref() {
        Some(name) => match chip8_cli::profile::platform_from_name(name) {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };
    let result = match args.rom {
        Some(r) => {
            if args.headless {
                chip8_cli::run_headless(
                    &r,
                    args.frames,
                    args.keys.as_deref(),
                    args.screenshot.as_deref(),
                    platform,
                    args.wav.as_deref(),
                )
            } else {
                if args.wav.is_some() {
                    eprintln!("error: --wav needs --headless");
                    return ExitCode::FAILURE;
                }
                chip8_cli::run_tui(Some(&r))
            }
        }
        None if args.headless => {
            eprintln!("error: no ROM given");
            return ExitCode::FAILURE;
        }
        None => chip8_cli::run_tui(None), // no arguments: the full-screen ROM list
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
