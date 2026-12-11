#!/usr/bin/env bash
# Benchmark against the pinned upstream oracle (master prompt section 23).
# Uses hyperfine when available, otherwise a fixed-run wall-time loop.
set -euo pipefail
cd "$(dirname "$0")/.."

RUSTFETCH=./target/release/rustfetch
UPSTREAM=${RUSTFETCH_UPSTREAM_BIN:-./build-upstream/fastfetch}
WARMUP=10
RUNS=${RUSTFETCH_BENCH_RUNS:-100}

echo "== environment =="
uname -srmo
echo "rustfetch: $($RUSTFETCH --version)"
[ -x "$UPSTREAM" ] && echo "upstream: $($UPSTREAM --version | head -1)" || echo "upstream: not available"

bench() {
    local label="$1"; shift
    if command -v hyperfine >/dev/null 2>&1; then
        hyperfine --warmup "$WARMUP" --runs "$RUNS" --style basic "$@"
    else
        echo "hyperfine not found; fallback timing ($RUNS runs, best/median):"
        for cmd in "$@"; do
            times=()
            for _ in $(seq 1 "$RUNS"); do
                s=$(date +%s%N)
                sh -c "$cmd" >/dev/null 2>&1
                e=$(date +%s%N)
                times+=($(( (e - s) / 1000 )))
            done
            sorted=($(printf '%s\n' "${times[@]}" | sort -n))
            best=${sorted[0]}
            median=${sorted[$((RUNS / 2))]}
            echo "  $label [$(echo "$cmd" | head -c 40)...] best=${best}us median=${median}us"
        done
    fi
}

echo "== rustfetch full default structure =="
bench rustfetch "$RUSTFETCH --pipe false > /dev/null"
if [ -x "$UPSTREAM" ]; then
    echo "== upstream same structure =="
    bench upstream "$UPSTREAM --pipe false > /dev/null"
fi
echo "== rustfetch JSON mode =="
bench rustfetch-json "$RUSTFETCH --format json > /dev/null"

echo "== binary size =="
ls -la target/release/rustfetch | awk '{print "rustfetch (stripped): " $5 " bytes"}'
[ -x "$UPSTREAM" ] && ls -la "$UPSTREAM" | awk '{print "upstream: " $5 " bytes"}'
