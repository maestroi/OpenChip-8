#!/bin/sh
# Gate for every increment: the repo's own build/check + tests only.
# Never add GOAL acceptance checks (ROM pass screens, reference compares) here.
set -e

cd "$(dirname "$0")"

if [ ! -f Cargo.toml ]; then
    echo "verify: no Cargo.toml yet (repo has no Rust code) - nothing to check"
    exit 0
fi

echo "== fmt =="
cargo fmt --all -- --check

echo "== clippy =="
cargo clippy --workspace --all-targets -- -D warnings

echo "== tests =="
cargo test --workspace

echo "verify: OK"
