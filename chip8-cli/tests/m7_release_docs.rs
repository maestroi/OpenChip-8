//! M7 "Done means, conformed" — release-readiness docs gate.
//!
//! Expected values come from GOAL.md "Done means" (a README XO-CHIP section
//! covering the platform, the colours, the two games and their keys and
//! `--wav`; the Cargo.toml version moves to the next minor, 0.2.0) and from
//! checks/xo7.sh, not from this repo's own output. Red on the 0.1.0 tree
//! (no XO-CHIP section, version 0.1.0, no `## 0.2.0` changelog section).

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("chip8-cli has a parent dir")
        .to_path_buf()
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

#[test]
fn readme_documents_the_xo_chip_platform() {
    let readme = read("README.md");
    let lower = readme.to_lowercase();
    assert!(
        lower.contains("xo-chip"),
        "README has no XO-CHIP section (GOAL Done means: README XO-CHIP section)"
    );
}

#[test]
fn readme_documents_the_colours() {
    let readme = read("README.md");
    let lower = readme.to_lowercase();
    assert!(
        lower.contains("colour") || lower.contains("color"),
        "README documents no colours"
    );
}

#[test]
fn readme_names_both_games_and_their_keys() {
    let readme = read("README.md");
    let lower = readme.to_lowercase();
    assert!(
        lower.contains("chicken scratch"),
        "README does not mention Chicken Scratch"
    );
    assert!(lower.contains("skyward"), "README does not mention Skyward");
    // Both games' keys must be documented, per GOAL Done means and the
    // profiles' key help ("E/6 start, WASD move" / "press 1 to start, WASD move").
    assert!(
        lower.contains("e/6"),
        "README documents no Chicken Scratch start key (E/6)"
    );
    assert!(lower.contains("wasd"), "README documents no WASD move keys");
    assert!(
        lower.contains("press 1") || lower.contains("1 to start") || lower.contains("1 starts"),
        "README documents no Skyward start key (1)"
    );
}

#[test]
fn readme_documents_the_wav_flag() {
    let readme = read("README.md");
    assert!(
        readme.contains("--wav"),
        "README does not document --wav (GOAL Done means)"
    );
}

#[test]
fn crate_version_is_the_next_minor() {
    let manifest = read("chip8-cli/Cargo.toml");
    assert!(
        manifest.contains("version = \"0.2.0\""),
        "chip8-cli/Cargo.toml is not version 0.2.0 (GOAL Done means: next minor)"
    );
}

#[test]
fn changelog_has_a_section_for_the_new_version() {
    let changelog = read("CHANGELOG.md");
    assert!(
        changelog.lines().any(|l| l.starts_with("## 0.2.0")),
        "CHANGELOG.md has no ## 0.2.0 section (release notes come from it)"
    );
}
