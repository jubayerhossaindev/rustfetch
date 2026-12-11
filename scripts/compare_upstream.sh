#!/usr/bin/env bash
# Differential test against the pinned upstream oracle (tag 2.72.0).
# Compares JSON result shapes (types and field names) module by module.
set -euo pipefail
cd "$(dirname "$0")/.."

RUSTFETCH=${RUSTFETCH_BIN:-./target/release/rustfetch}
UPSTREAM=${RUSTFETCH_UPSTREAM_BIN:-./build-upstream/fastfetch}

if [ ! -x "$UPSTREAM" ]; then
    echo "upstream oracle not found at $UPSTREAM"
    echo "build it: cmake -S reference -B build-upstream && make -C build-upstream -j"
    exit 1
fi

"$RUSTFETCH" --format json > /tmp/rustfetch-diff.json
"$UPSTREAM" --format json > /tmp/upstream-diff.json

python3 - "$RUSTFETCH" "$UPSTREAM" <<'EOF'
import json, sys
o = json.load(open('/tmp/upstream-diff.json'))
m = json.load(open('/tmp/rustfetch-diff.json'))
omap = {x['type']: x for x in o}
mmap = {x['type']: x for x in m}

def shape(x):
    r = x.get('result')
    if isinstance(r, dict): return list(r.keys())
    if isinstance(r, list): return '[]' if not r else 'obj-list' if isinstance(r[0], dict) else 'scalar-list'
    if r is None: return 'error'
    return 'scalar'

common = sorted(set(omap) & set(mmap))
diffs = 0
for t in common:
    ok, mk = shape(omap[t]), shape(mmap[t])
    if ok != mk:
        diffs += 1
        print(f"DIFF {t}:\n  upstream={ok}\n  rustfetch    ={mk}")
print(f"{len(common)-diffs}/{len(common)} module JSON shapes match")
sys.exit(1 if diffs else 0)
EOF
