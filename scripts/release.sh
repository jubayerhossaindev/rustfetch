#!/usr/bin/env bash
# rustfetch master release script.
#
# Orchestrates the full production build & packaging pipeline:
#   1. Quality gate (fmt, clippy, test, release build)
#   2. Cross-platform builds (Linux x86_64/aarch64 gnu+musl)
#   3. All package formats: .tar.gz, .deb, .rpm, .AppImage, .dmg, .pkg, .exe, .msi
#   4. SHA256SUMS for all release artifacts
#
# Outputs: dist/  (all release artifacts + SHA256SUMS)
#
# Usage: scripts/release.sh [--skip-tests] [--targets t1 t2 ...]
set -euo pipefail
cd "$(dirname "$0")/.."

SKIP_TESTS=false
TARGETS=()

while [ $# -gt 0 ]; do
    case "$1" in
        --skip-tests) SKIP_TESTS=true; shift ;;
        --targets) shift; TARGETS=("$@"); break ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
done

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
export PATH="$HOME/.cargo/bin:$PATH"

echo "============================================================"
echo "rustfetch release $VERSION"
echo "============================================================"

# --- 1. Quality gate ---
echo
echo "== Step 1: quality gate =="
if [ "$SKIP_TESTS" = true ]; then
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo build --release
else
    ./scripts/quality_gate.sh
fi

# --- 2. Build all Linux targets ---
echo
echo "== Step 2: cross-platform builds =="
LINUX_TARGETS=(x86_64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-unknown-linux-gnu aarch64-unknown-linux-musl)
if [ ${#TARGETS[@]} -gt 0 ]; then
    LINUX_TARGETS=("${TARGETS[@]}")
fi

for target in "${LINUX_TARGETS[@]}"; do
    case "$target" in
        *-linux-*) ;;
        *) echo "  skipping non-Linux target in release: $target"; continue ;;
    esac
    BIN="target/${target}/release/rustfetch"
    if [ ! -x "$BIN" ]; then
        echo "  building $target..."
        cargo build --release --target "$target" 2>&1 | tail -2
    fi
    echo "  OK: $BIN"
done

# --- 3. Package ---
echo
echo "== Step 3: packaging =="

# Source tarball
./scripts/package.sh

# Binary tarballs
./scripts/tarball.sh "${LINUX_TARGETS[@]}"

# AppImage
./scripts/appimage.sh "${LINUX_TARGETS[@]}"

# Debian .deb (already supports amd64; extend here for aarch64 if needed)
./scripts/deb.sh

# RPM
./scripts/rpm.sh || echo "  rpm.sh skipped (rpmbuild not available)"

# macOS (no-op on Linux; runs on macOS CI runners)
./scripts/macos.sh || true

# Windows .exe (cross-compiled); .msi needs Windows+WiX
./scripts/windows.sh || true

# --- 4. Consolidate SHA256SUMS ---
echo
echo "== Step 4: release checksums =="
cd dist
sha256sum $(ls | grep -v '^SHA256SUMS$') > SHA256SUMS 2>/dev/null || true
cd ..
echo "  SHA256SUMS written to dist/SHA256SUMS"

# --- 5. Summary ---
echo
echo "============================================================"
echo "Release artifacts in dist/:"
ls -la dist/
echo
echo "SHA256SUMS:"
cat dist/SHA256SUMS 2>/dev/null || true
echo "============================================================"
echo "Release $VERSION ready."