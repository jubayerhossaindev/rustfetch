#!/usr/bin/env bash
# Full local and CI quality gate.
set -euo pipefail
cd "$(dirname "$0")/.."

# Git does not retain empty directories; tests rely on several of them.
bash scripts/make_fixtures.sh

cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release --target x86_64-unknown-linux-gnu

BIN="target/x86_64-unknown-linux-gnu/release/rustfetch"
"$BIN" --help >/dev/null
"$BIN" --version >/dev/null
"$BIN" --pipe true >/dev/null
"$BIN" --format json | python3 -m json.tool >/dev/null
"$BIN" | head -1 >/dev/null

echo "quality gate: PASS"
