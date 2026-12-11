#!/usr/bin/env bash
# Install-and-run smoke tests inside distribution containers (section 27).
# Requires docker or podman; without them this prints what to run by hand.
set -uo pipefail

ENGINE=""
command -v docker >/dev/null 2>&1 && ENGINE=docker
command -v podman >/dev/null 2>&1 && [ -z "$ENGINE" ] && ENGINE=podman

if [ -z "$ENGINE" ]; then
    cat <<'EOF'
No container engine found. BLOCKED (recorded in BLOCKERS.md).
Manual verification steps (run on any machine with docker):
  for img in ubuntu:24.04 fedora:41 archlinux alpine:3.21; do
    docker run --rm -v $PWD/target/x86_64-unknown-linux-musl/release:/bin:ro $img /bin/rustfetch --pipe false
  done
EOF
    exit 0
fi

for img in ubuntu:24.04 fedora:41 archlinux alpine:3.21; do
    echo "== $img =="
    "$ENGINE" run --rm -v "$(pwd)/target/x86_64-unknown-linux-musl/release:/rustfetchbin:ro" "$img" \
        /rustfetchbin/rustfetch --pipe false > /dev/null && echo "  PASS" || echo "  FAIL"
done
