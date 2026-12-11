#!/usr/bin/env bash
# Build architecture-specific Fedora/RHEL RPM packages for rustfetch.
# Usage: scripts/rpm.sh [x86_64|aarch64 ...]
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
export PATH="$HOME/.cargo/bin:$PATH"

if (( $# )); then
    ARCHES=("$@")
else
    ARCHES=(x86_64)
fi

if ! command -v rpmbuild >/dev/null 2>&1; then
    echo "rpm.sh: rpmbuild is required (install the rpm build tools)." >&2
    exit 1
fi

mkdir -p dist
TOPDIR="$HOME/rpmbuild"
mkdir -p "$TOPDIR/SOURCES" "$TOPDIR/SPECS" "$TOPDIR/BUILD" "$TOPDIR/RPMS" "$TOPDIR/SRPMS"

SOURCE_TARBALL="dist/rustfetch-${VERSION}-src.tar.gz"
if [[ ! -f "$SOURCE_TARBALL" ]]; then
    echo "rpm.sh: source tarball missing; run scripts/package.sh first." >&2
    exit 1
fi
cp "$SOURCE_TARBALL" "$TOPDIR/SOURCES/"
cp packaging/rustfetch.spec "$TOPDIR/SPECS/"

host_arch="$(rpm --eval '%{_target_cpu}')"
for arch in "${ARCHES[@]}"; do
    case "$arch" in
        x86_64) target="x86_64-unknown-linux-musl" ;;
        aarch64) target="aarch64-unknown-linux-musl" ;;
        *) echo "rpm.sh: unsupported architecture '$arch'" >&2; exit 2 ;;
    esac

    if [[ "$arch" != "$host_arch" ]]; then
        echo "rpm.sh: RPM packaging is native-only (host=$host_arch, requested=$arch)." >&2
        echo "Run this script on a native $arch runner." >&2
        exit 2
    fi

    binary="target/$target/release/rustfetch"
    if [[ ! -x "$binary" ]]; then
        cargo build --locked --release --target "$target"
    fi
    test -x "$binary"
    install -m 0644 "$binary" "$TOPDIR/SOURCES/rustfetch"

    rpmbuild -bb --define "_topdir $TOPDIR" "$TOPDIR/SPECS/rustfetch.spec"

    rpm_path="$TOPDIR/RPMS/$arch/rustfetch-$VERSION-1.$arch.rpm"
    if [[ ! -f "$rpm_path" ]]; then
        echo "rpm.sh: expected RPM not produced: $rpm_path" >&2
        exit 1
    fi
    install -m 0644 "$rpm_path" "dist/rustfetch-$VERSION-1.$arch.rpm"
    package="dist/rustfetch-$VERSION-1.$arch.rpm"
    rpm -qpl "$package"
    packaged_logo_count="$(rpm -qpl "$package" | grep -Ec '^/usr/share/rustfetch/logos/.+\.txt
done

echo "rpm.sh: all requested RPMs built and inspected."
 || true)"
    if [[ "$packaged_logo_count" -ne 534 ]]; then
        echo "rpm.sh: expected 534 bundled logos, found $packaged_logo_count." >&2
        exit 1
    fi
    test "$(rpm -qp --qf '%{ARCH}' "$package")" = "$arch"
done

echo "rpm.sh: all requested RPMs built and inspected."
