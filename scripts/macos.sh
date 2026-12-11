#!/usr/bin/env bash
# Build macOS release artifacts (.tar.gz, .pkg, .dmg) for rustfetch.
#
# Output:
#   dist/rustfetch-<version>-x86_64-apple-darwin.tar.gz
#   dist/rustfetch-<version>-aarch64-apple-darwin.tar.gz
#   dist/rustfetch-<version>-x86_64-apple-darwin.pkg   (macOS only)
#   dist/rustfetch-<version>-aarch64-apple-darwin.pkg   (macOS only)
#   dist/rustfetch-<version>-x86_64-apple-darwin.dmg    (macOS only)
#   dist/rustfetch-<version>-aarch64-apple-darwin.dmg   (macOS only)
#
# Prerequisites (macOS host):
#   - Rust targets: x86_64-apple-darwin, aarch64-apple-darwin
#   - productbuild, pkgutil, hdiutil (macOS built-in)
#
# Usage: scripts/macos.sh [target...]
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"

# macOS packaging tools only exist on macOS
if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "macos.sh: macOS packaging requires a macOS host (hdiutil, productbuild)."
    echo "  On Linux this script prepares the build matrix for CI macOS runners."
    echo "  Targets: x86_64-apple-darwin, aarch64-apple-darwin"
    exit 0
fi

export PATH="$HOME/.cargo/bin:$PATH"

TARGETS=("${@:-x86_64-apple-darwin aarch64-apple-darwin}")

mkdir -p dist

for target in "${TARGETS[@]}"; do
    echo "== macos: $target =="

    BIN="target/${target}/release/rustfetch"
    if [ ! -x "$BIN" ]; then
        echo "  building release binary for $target..."
        cargo build --release --target "$target" 2>&1 | tail -2
    fi
    if [ ! -x "$BIN" ]; then
        echo "  ERROR: binary not found at $BIN" >&2
        exit 1
    fi

    STAGE="$(mktemp -d "${TMPDIR:-/tmp}/rustfetch-macos.XXXXXX")"
    trap 'rm -rf "$STAGE"' EXIT
    PKGROOT="$STAGE/pkgroot"

    mkdir -p "$PKGROOT/usr/local/bin" \
        "$PKGROOT/usr/local/share/man/man1" \
        "$PKGROOT/usr/local/share/doc/rustfetch/third-party-licenses" \
        "$PKGROOT/usr/local/share/doc/rustfetch" \
        "$PKGROOT/usr/local/share/rustfetch/logos"

    install -m 0755 "$BIN" "$PKGROOT/usr/local/bin/rustfetch"
    gzip -9n -c man/rustfetch.1 > "$PKGROOT/usr/local/share/man/man1/rustfetch.1.gz"
    install -m 0644 README.md "$PKGROOT/usr/local/share/doc/rustfetch/README"
    install -m 0644 LICENSE "$PKGROOT/usr/local/share/doc/rustfetch/LICENSE"
    install -m 0644 NOTICE "$PKGROOT/usr/local/share/doc/rustfetch/NOTICE"
    install -m 0644 THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt "$PKGROOT/usr/local/share/doc/rustfetch/third-party-licenses/FASTFETCH-MIT.txt"
    bash scripts/install-logos.sh "$PKGROOT/usr/local/share/rustfetch/logos"
    gzip -9n -c CHANGELOG.md > "$PKGROOT/usr/local/share/doc/rustfetch/CHANGELOG.gz"

    # --- .tar.gz ---
    TAR_STAGE="$(mktemp -d "${TMPDIR:-/tmp}/rustfetch-macostar.XXXXXX")"
    NAME="rustfetch-${VERSION}-${target}"
    mkdir -p "$TAR_STAGE/$NAME"
    cp -a "$PKGROOT/usr" "$TAR_STAGE/$NAME/usr"
    ( cd "$TAR_STAGE" && tar czf "dist/${NAME}.tar.gz" "$NAME" )
    echo "  OK: dist/${NAME}.tar.gz"

    # --- .pkg ---
    PKG_ID="io.github.jubayerhossain.rustfetch"
    PKG_OUT="dist/rustfetch-${VERSION}-${target}.pkg"
    mkdir -p "$STAGE/pkgscripts"
    cat > "$STAGE/pkgscripts/Welcome" <<'WELCOME_EOF'
rustfetch — System Information Tool
A fast, small and safe system information tool in the spirit of fastfetch.
WELCOME_EOF

    pkgbuild --root "$PKGROOT" \
        --identifier "$PKG_ID" \
        --version "$VERSION" \
        --install-location "/" \
        "$PKG_OUT" 2>&1 | tail -2
    echo "  OK: $PKG_OUT"

    # --- .dmg ---
    DMG_OUT="dist/rustfetch-${VERSION}-${target}.dmg"
    VOL_NAME="rustfetch-${VERSION}"
    DMG_STAGE="$(mktemp -d "${TMPDIR:-/tmp}/rustfetch-dmg.XXXXXX")"
    mkdir -p "$DMG_STAGE/$VOL_NAME"
    cp "$PKG_OUT" "$DMG_STAGE/$VOL_NAME/"
    cp README.md "$DMG_STAGE/$VOL_NAME/README"
    cp LICENSE "$DMG_STAGE/$VOL_NAME/LICENSE"

    hdiutil create -srcfolder "$DMG_STAGE/$VOL_NAME" \
        -volname "$VOL_NAME" \
        -fs HFS+ \
        -format UDZO \
        -o "$DMG_OUT" 2>&1 | tail -2
    echo "  OK: $DMG_OUT"
done

echo "macos.sh: all macOS artifacts built in dist/"