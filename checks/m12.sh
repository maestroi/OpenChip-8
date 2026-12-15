#!/bin/sh
# checks/m12.sh — milestone M12 acceptance check: "Done means", conformed.
#   CI runs ./verify.sh (build/tests/clippy/fmt) on push and pull request with a
#   build cache; a pushed v* tag builds the linux x86_64 binary and publishes a
#   GitHub Release whose notes are that version's CHANGELOG.md section, and the
#   tag must match the manifest version; both workflows parse as YAML (actionlint
#   runs when installed); README covers install (Releases download or
#   cargo install --path chip8-cli), how to play, the key map and the platforms;
#   CHANGELOG.md has a section for the manifest version; ./verify.sh is green.
# Convention: checks/README.md. POSIX sh only (dash). Exits 0 exactly while M12
# is met; on failure prints one "M12 not met: <reason>" line on stderr, exit 1.
set -u

cd "$(dirname "$0")/.." || exit 1
root=$(pwd)

fail() {
    echo "checks/m12.sh: M12 not met: $*" >&2
    exit 1
}

command -v python3 >/dev/null 2>&1 || fail "python3 not installed"
[ -f "$root/.github/workflows/ci.yml" ]      || fail ".github/workflows/ci.yml is missing"
[ -f "$root/.github/workflows/release.yml" ] || fail ".github/workflows/release.yml is missing"

# 1. both workflows parse as YAML; actionlint when installed.
python3 - "$root/.github/workflows/ci.yml" "$root/.github/workflows/release.yml" <<'EOF' || fail "workflow files do not parse as YAML"
import sys
try:
    import yaml
except ImportError:
    print("checks/m12.sh: PyYAML not installed", file=sys.stderr)
    sys.exit(1)
for path in sys.argv[1:]:
    with open(path) as f:
        yaml.safe_load(f)
EOF
if command -v actionlint >/dev/null 2>&1; then
    (cd "$root" && actionlint) || fail "actionlint reports problems in .github/workflows"
else
    echo "checks/m12.sh: actionlint not installed (YAML parse is the local bar)"
fi

# 2. CI: push + pull_request, ./verify.sh, build cache.
grep -q 'pull_request:' "$root/.github/workflows/ci.yml" || fail "ci.yml does not run on pull_request"
grep -q 'verify.sh'     "$root/.github/workflows/ci.yml" || fail "ci.yml does not run ./verify.sh"
grep -Eq 'rust-cache|actions/cache' "$root/.github/workflows/ci.yml" ||
    fail "ci.yml does not cache the build"

# 3. release: v* tags, tag == manifest version, linux x86_64, CHANGELOG notes.
grep -q 'tags:'            "$root/.github/workflows/release.yml" || fail "release.yml is not tag-triggered"
grep -q 'x86_64-unknown-linux-gnu' "$root/.github/workflows/release.yml" ||
    fail "release.yml does not build the linux x86_64 binary"
grep -q 'CHANGELOG'        "$root/.github/workflows/release.yml" || fail "release.yml does not use CHANGELOG.md as notes"
grep -Eq 'action-gh-release|gh release' "$root/.github/workflows/release.yml" ||
    fail "release.yml does not publish a GitHub Release"
ver=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' "$root/chip8-cli/Cargo.toml" | head -n1)
[ -n "$ver" ] || fail "no version in chip8-cli/Cargo.toml"
grep -q 'Cargo.toml' "$root/.github/workflows/release.yml" ||
    fail "release.yml does not check the tag against the manifest version"

# 4. README: install, how to play, key map, platforms.
grep -Eqi 'releases|cargo install --path chip8-cli' "$root/README.md" ||
    fail "README lacks install instructions (Releases download or cargo install --path chip8-cli)"
grep -Eqi 'play|usage' "$root/README.md" || fail "README lacks how-to-play"
grep -q 'Z X C V'      "$root/README.md" || fail "README lacks the key map"
grep -Eqi 'platform'   "$root/README.md" || fail "README lacks the platforms and how to pick one"

# 5. CHANGELOG has the manifest version's section; the gate itself is green.
grep -q "^## $ver" "$root/CHANGELOG.md" || fail "CHANGELOG.md has no '## $ver' section"
"$root/verify.sh" >/dev/null 2>&1 || fail "./verify.sh is not green"

exit 0