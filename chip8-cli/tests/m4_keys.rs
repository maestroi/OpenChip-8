//! M4 --keys script test: the exact script shape checks/m4.sh uses, driven against
//! the real roms/6-keypad.ch8 through the real binary. Menu item 1 (EX9E DOWN) is
//! selected by pressing '1' at frame 10 and releasing at frame 16; the tested key is
//! then held from frame 30. Ground truth: the ROM lights the pressed key's value, so
//! a held key's screenshot must differ from the no-key-hold baseline, and two
//! different keys must light different screens (map injectivity).
//! Red before M4: the binary rejects --keys ("--keys script support lands in M4").

use std::path::{Path, PathBuf};
use std::process::Command;

const ROM: &str = "../roms/6-keypad.ch8";

fn tmp() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.m4-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(script: &str, shot: &str) -> std::process::Output {
    let keys = tmp().join(format!("{shot}.keys"));
    std::fs::write(&keys, script).unwrap();
    let out = tmp().join(format!("{shot}.ppm"));
    let rom = Path::new(env!("CARGO_MANIFEST_DIR")).join(ROM);
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args([
            "--headless",
            "--frames",
            "240",
            "--keys",
            keys.to_str().unwrap(),
            "--screenshot",
            out.to_str().unwrap(),
            rom.to_str().unwrap(),
        ])
        .output()
        .unwrap()
}

fn read(shot: &str) -> Vec<u8> {
    std::fs::read(tmp().join(format!("{shot}.ppm"))).unwrap()
}

#[test]
fn held_key_lights_a_distinct_screen() {
    let base = run("10 1 press\n16 1 release\n", "base");
    assert!(
        base.status.success(),
        "baseline run failed: {}",
        String::from_utf8_lossy(&base.stderr)
    );
    let q = run("10 1 press\n16 1 release\n30 q press\n", "q");
    assert!(
        q.status.success(),
        "key q run failed: {}",
        String::from_utf8_lossy(&q.stderr)
    );
    let w = run("10 1 press\n16 1 release\n30 w press\n", "w");
    assert!(
        w.status.success(),
        "key w run failed: {}",
        String::from_utf8_lossy(&w.stderr)
    );
    let base_px = read("base");
    let q_px = read("q");
    let w_px = read("w");
    assert_ne!(
        base_px, q_px,
        "key q lit nothing: screen identical to the no-key baseline"
    );
    assert_ne!(
        q_px, w_px,
        "keys q and w light the same screen: the key map is not injective"
    );
}

#[test]
fn bad_keys_line_is_one_error_and_exit_1() {
    let keys = tmp().join("bad.keys");
    std::fs::write(&keys, "10 zzz press\n").unwrap();
    let out = tmp().join("bad.ppm");
    let rom = Path::new(env!("CARGO_MANIFEST_DIR")).join(ROM);
    let output = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args([
            "--headless",
            "--frames",
            "10",
            "--keys",
            keys.to_str().unwrap(),
            "--screenshot",
            out.to_str().unwrap(),
            rom.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!output.status.success(), "an unknown key must not run");
    let err = String::from_utf8_lossy(&output.stderr);
    assert_eq!(err.lines().count(), 1, "stderr must be one line: {err:?}");
    assert!(
        err.contains("zzz"),
        "the error must name the bad key, got: {err:?}"
    );
}
