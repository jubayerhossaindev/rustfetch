#!/usr/bin/env bash
# Quality gate (master prompt section 25). Must pass before every commit.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
./target/release/rustfetch > /dev/null
./target/release/rustfetch --format json > /dev/null
./target/release/rustfetch | head -1 > /dev/null
echo "quality gate: PASS"
