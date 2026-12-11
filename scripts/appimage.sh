#!/usr/bin/env bash
# Build an AppImage for rustfetch (x86_64 and aarch64).
#
# Output:
#   dist/rustfetch-<version>-x86_64.AppImage
#   dist/rustfetch-<version>-aarch64.AppImage
#
# Builds an AppDir and, if appimagetool is available, produces a
# relocatable AppImage. Otherwise the AppDir is left in dist/ for
# manual finishing with appimagetool.
#
# Prerequisites: appimagetool (optional, for final .AppImage bundle)
#
# Usage: scripts/appimage.sh [target...]
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
export PATH="$HOME/.cargo/bin:$PATH"

TARGETS=("${@:-x86_64-unknown-linux-musl aarch64-unknown-linux-musl}")

mkdir -p dist

for target in "${TARGETS[@]}"; do
    echo "== appimage: $target =="

    BIN="target/${target}/release/rustfetch"
    if [ ! -x "$BIN" ]; then
        echo "  building release binary for $target..."
        cargo build --release --target "$target" 2>&1 | tail -2
    fi
    if [ ! -x "$BIN" ]; then
        echo "  ERROR: binary not found at $BIN" >&2
        exit 1
    fi

    APPDIR="dist/rustfetch-${VERSION}-${target}.AppDir"
    rm -rf "$APPDIR"
    mkdir -p "$APPDIR/usr/bin" \
        "$APPDIR/usr/share/applications" \
        "$APPDIR/usr/share/icons/hicolor/scalable/apps" \
        "$APPDIR/usr/share/man/man1" \
        "$APPDIR/usr/share/doc/rustfetch/third-party-licenses" \
        "$APPDIR/usr/share/doc/rustfetch" \
        "$APPDIR/usr/share/rustfetch/logos"

    # AppRun (entry point)
    cat > "$APPDIR/AppRun" <<'APPRUN_EOF'
#!/usr/bin/env bash
set -euo pipefail
APPDIR="${APPDIR:-$(dirname "$(readlink -f "$0")")}"
exec "$APPDIR/usr/bin/rustfetch" "$@"
APPRUN_EOF
    chmod 0755 "$APPDIR/AppRun"

    # Binary
    install -m 0755 "$BIN" "$APPDIR/usr/bin/rustfetch"

    # Desktop file
    cat > "$APPDIR/usr/share/applications/rustfetch.desktop" <<DESKTOP_EOF
[Desktop Entry]
Name=rustfetch
GenericName=System Information Tool
Comment=Fast, small and safe system information tool in the spirit of fastfetch
Exec=rustfetch
Icon=rustfetch
Terminal=true
Type=Application
Categories=System;Monitor;
Keywords=system;info;fetch;hardware;
DESKTOP_EOF

    # Icon (simple SVG placeholder)
    cat > "$APPDIR/usr/share/icons/hicolor/scalable/apps/rustfetch.svg" <<'ICON_EOF'
<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">
  <rect width="256" height="256" rx="32" fill="#1a1a2e"/>
  <text x="128" y="140" font-family="sans-serif" font-size="48" text-anchor="middle" fill="#e94567" font-weight="bold">RF</text>
  <text x="128" y="200" font-family="sans-serif" font-size="16" text-anchor="middle" fill="#c5c5c5">rustfetch</text>
</svg>
ICON_EOF

    # Man page
    gzip -9n -c man/rustfetch.1 > "$APPDIR/usr/share/man/man1/rustfetch.1.gz"

    # Docs
    install -m 0644 README.md "$APPDIR/usr/share/doc/rustfetch/README"
    install -m 0644 LICENSE "$APPDIR/usr/share/doc/rustfetch/LICENSE"
    install -m 0644 NOTICE "$APPDIR/usr/share/doc/rustfetch/NOTICE"
    install -m 0644 THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt "$APPDIR/usr/share/doc/rustfetch/third-party-licenses/FASTFETCH-MIT.txt"
    bash scripts/install-logos.sh "$APPDIR/usr/share/rustfetch/logos"
    gzip -9n -c CHANGELOG.md > "$APPDIR/usr/share/doc/rustfetch/CHANGELOG.gz"

    OUT="$PWD/dist/rustfetch-${VERSION}-${target}.AppImage"

    if command -v appimagetool >/dev/null 2>&1; then
        echo "  building AppImage with appimagetool..."
        ( cd "$APPDIR" && appimagetool . "$OUT" ) 2>&1 | tail -3
        chmod 0755 "$OUT"
        echo "  OK: $OUT"
    else
        echo "  appimagetool not found; AppDir ready at $APPDIR"
        echo "  Finish with: appimagetool $APPDIR $OUT"
    fi
done

echo "appimage.sh: done"