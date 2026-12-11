#!/usr/bin/env bash
# Build Fedora/RHEL .rpm packages for rustfetch.
#
# Output:
#   dist/rustfetch-<version>-1.<arch>.rpm
#
# Prerequisites: rpmbuild (rpm-build package)
#
# Usage: scripts/rpm.sh [arch...]
#   No args: build x86_64 and aarch64.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
export PATH="$HOME/.cargo/bin:$PATH"

ARCHES=("${@:-x86_64 aarch64}")

if ! command -v rpmbuild >/dev/null 2>&1; then
    echo "rpm.sh: rpmbuild not found. Install rpm-build and re-run." >&2
    echo "  The spec file is at packaging/rustfetch.spec" >&2
    echo "  Build manually with: rpmbuild -ba packaging/rustfetch.spec" >&2
    exit 1
fi

mkdir -p dist

# Prepare source tarball (rpmbuild needs Source0)
tarball_out="dist/rustfetch-${VERSION}-src.tar.gz"
if [ ! -f "$tarball_out" ]; then
    echo "rpm.sh: source tarball not found at $tarball_out"
    echo "  Run scripts/package.sh first to generate it."
    exit 1
fi

# rpmbuild needs the tarball in ~/rpmbuild/SOURCES
mkdir -p "$HOME/rpmbuild/{SOURCES,SPECS,BUILD,RPMS,SRPMS}"
cp "$tarball_out" "$HOME/rpmbuild/SOURCES/"
cp packaging/rustfetch.spec "$HOME/rpmbuild/SPECS/"

for arch in "${ARCHES[@]}"; do
    echo "== rpm: $arch =="

    # Determine the Rust target for this architecture
    case "$arch" in
        x86_64) target="x86_64-unknown-linux-musl" ;;
        aarch64) target="aarch64-unknown-linux-musl" ;;
        *) echo "  skipping unsupported arch: $arch"; continue ;;
    esac

    BIN="target/${target}/release/rustfetch"
    if [ ! -x "$BIN" ]; then
        echo "  building release binary for $target..."
        cargo build --release --target "$target" 2>&1 | tail -2
    fi

    # Copy binary into the spec's expected location (rpmbuild _topdir build)
    mkdir -p "$HOME/rpmbuild/BUILD/rustfetch-${VERSION}"
    cp "$BIN" "$HOME/rpmbuild/BUILD/rustfetch-${VERSION}/rustfetch"

    echo "  running rpmbuild for $arch..."
    rpmbuild -ba --target "$arch" "$HOME/rpmbuild/SPECS/rustfetch.spec" 2>&1 | tail -5

    RPM_OUT="$HOME/rpmbuild/RPMS/${arch}/rustfetch-${VERSION}-1.${arch}.rpm"
    if [ -f "$RPM_OUT" ]; then
        cp "$RPM_OUT" "dist/rustfetch-${VERSION}-1.${arch}.rpm"
        echo "  OK: dist/rustfetch-${VERSION}-1.${arch}.rpm"
    else
        echo "  ERROR: RPM not produced at $RPM_OUT" >&2
        exit 1
    fi
done

echo "rpm.sh: all RPMs built in dist/"