#!/bin/sh
# checks/xo7.sh — milestone M7 acceptance check: release-ready.
#   The repo's own gate (./verify.sh: fmt, clippy, tests) is green; the README
#   documents the XO-CHIP platform, its colours, both games and --wav; the
#   crate version has bumped to the next minor (0.2.0) and CHANGELOG.md carries
#   the matching ## 0.2.0 section. The v* tag itself is a person's act
#   (DIRECTION.md ruling: "the plan prepares it ... and never performs it"),
#   so the tag list is printed for information and never gated.
# Red-first: README/CHANGELOG/version still say 0.1.0 with no XO-CHIP docs,
# so this exits 1 today and turns green exactly when M7 lands.
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M7
# is met; on failure prints one "M7 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

fail() {
    echo "checks/xo7.sh: M7 not met: $*" >&2
    exit 1
}

command -v cargo >/dev/null 2>&1 || fail "cargo not installed"

# 1. the repo's own gate is green.
./verify.sh >/dev/null 2>&1 || fail "verify.sh is not green (fmt/clippy/tests)"

# 2. README documents the XO-CHIP goal: platform, colours, both games, --wav.
grep -qi 'xo-chip' "$root/README.md"      || fail "README has no XO-CHIP section"
grep -Eqi 'colour|color' "$root/README.md" || fail "README documents no colours"
grep -qi 'chicken scratch' "$root/README.md" || fail "README does not mention Chicken Scratch"
grep -qi 'skyward' "$root/README.md"      || fail "README does not mention Skyward"
grep -q -- '--wav' "$root/README.md"      || fail "README does not document --wav"

# 3. version bumped to the next minor, CHANGELOG carries the section.
grep -Eq '^version = "0\.2\.0"' "$root/chip8-cli/Cargo.toml" ||
    fail "chip8-cli/Cargo.toml is not version 0.2.0 (M7 bumps the next minor)"
grep -Eq '^## 0\.2\.0' "$root/CHANGELOG.md" ||
    fail "CHANGELOG.md has no ## 0.2.0 section"

# informational: the release tag is a person's act (DIRECTION.md), never gated.
echo "checks/xo7.sh: v* tags present: $(git tag -l 'v*' | tr '\n' ' ')"

exit 0