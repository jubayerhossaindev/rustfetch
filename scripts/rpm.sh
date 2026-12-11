#!/usr/bin/env bash
# Build architecture-native Fedora/RHEL RPM packages for rustfetch.
# Usage: scripts/rpm.sh [x86_64|aarch64 ...]
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
export PATH="$HOME/.cargo/bin:$PATH"

if (( $# == 0 )); then
    set -- x86_64
fi

if ! command -v rpmbuild >/dev/null 2>&1 || ! command -v rpm >/dev/null 2>&1; then
    echo "rpm.sh: rpm and rpmbuild are required (install the rpm package)." >&2
    exit 1
fi

mkdir -p dist
TOPDIR="$HOME/rpmbuild"
mkdir -p "$TOPDIR/SOURCES" "$TOPDIR/SPECS" "$TOPDIR/BUILD" "$TOPDIR/RPMS" "$TOPDIR/SRPMS"

SOURCE_TARBALL="dist/rustfetch-$VERSION-src.tar.gz"
if [[ ! -f "$SOURCE_TARBALL" ]]; then
    echo "rpm.sh: source tarball missing; run scripts/package.sh first." >&2
    exit 1
fi

cp "$SOURCE_TARBALL" "$TOPDIR/SOURCES/"
sed "s/^Version: .*/Version: $VERSION/" packaging/rustfetch.spec > "$TOPDIR/SPECS/rustfetch.spec"

host_arch="$(rpm --eval '%{_target_cpu}')"
for arch in "$@"; do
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

    package="dist/rustfetch-$VERSION-1.$arch.rpm"
    install -m 0644 "$rpm_path" "$package"

    packaged_logo_count="$(rpm -qpl "$package" | grep -Ec '^/usr/share/rustfetch/logos/.+\.txt$' || true)"
    if [[ "$packaged_logo_count" -ne 534 ]]; then
        echo "rpm.sh: expected 534 bundled logos, found $packaged_logo_count." >&2
        exit 1
    fi

    rpm -qpl "$package"
    test "$(rpm -qp --qf '%{ARCH}' "$package")" = "$arch"
done

echo "rpm.sh: all requested RPMs built and inspected."
