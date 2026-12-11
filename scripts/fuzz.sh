#!/usr/bin/env bash
# Fuzz targets driver (master prompt section 24). cargo-fuzz needs nightly;
# per section 12 this runs ONLY inside a container, never on the host.
set -uo pipefail
cd "$(dirname "$0")/.."

if ! command -v cargo-fuzz >/dev/null 2>&1; then
    echo "cargo-fuzz not installed. BLOCKED (see BLOCKERS.md)."
    echo "Inside a container run:"
    echo "  cargo install cargo-fuzz"
    echo "  ./scripts/fuzz.sh 10   # seconds per target"
    exit 0
fi

SECS=${1:-10}
for target in jsonc_config format_string os_release mountinfo edid; do
    echo "== fuzz: $target (${SECS}s) =="
    cargo +nightly fuzz run "$target" -- -max_total_time="$SECS" || {
        echo "CRASH FOUND in $target"; exit 1;
    }
done
echo "fuzz: no crashes"
