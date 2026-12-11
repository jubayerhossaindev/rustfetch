#!/usr/bin/env bash
# Build Windows release artifacts (.exe, .msi) for rustfetch.
#
# Output:
#   dist/rustfetch-<version>-x86_64-pc-windows-gnu.exe
#   dist/rustfetch-<version>-x86_64-pc-windows-gnu.msi   (Windows + WiX required)
#
# Prerequisites (Windows host):
#   - Rust target: x86_64-pc-windows-gnu
#   - WiX Toolset (candle.exe, light.exe) for .msi
#
# Usage: scripts/windows.sh [target...]
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"

# Windows packaging tools only exist on Windows
if [[ "$(uname -s)" != MINGW* ]] && [[ "$(uname -s)" != MSYS* ]] && [[ "$(uname -s)" != CYGWIN* ]]; then
    echo "windows.sh: .msi packaging requires a Windows host with WiX Toolset."
    echo "  On Linux this script builds the .exe binary via cross-compilation."
    echo "  Target: x86_64-pc-windows-gnu"
fi

export PATH="$HOME/.cargo/bin:$PATH"

TARGETS=("${@:-x86_64-pc-windows-gnu}")

mkdir -p dist

for target in "${TARGETS[@]}"; do
    echo "== windows: $target =="

    BIN="target/${target}/release/rustfetch.exe"
    if [ ! -x "$BIN" ]; then
        echo "  building release binary for $target..."
        cargo build --release --target "$target" 2>&1 | tail -2
    fi
    if [ ! -x "$BIN" ]; then
        echo "  ERROR: binary not found at $BIN" >&2
        exit 1
    fi

    EXE_OUT="dist/rustfetch-${VERSION}-${target}.exe"
    cp "$BIN" "$EXE_OUT"
    echo "  OK: $EXE_OUT"

    # --- .msi (Windows + WiX only) ---
    if command -v candle.exe >/dev/null 2>&1 && command -v light.exe >/dev/null 2>&1; then
        echo "  building MSI with WiX..."
        MSI_OUT="dist/rustfetch-${VERSION}-${target}.msi"
        WXS_OBJ="dist/rustfetch-${VERSION}-${target}.wixobj"

        candle.exe -arch x64 -ext WixUIExtension \
            -dVersion="$VERSION" \
            -dSourceDir="$PWD" \
            -o "$WXS_OBJ" packaging/rustfetch.wxs 2>&1 | tail -3

        light.exe -ext WixUIExtension \
            -o "$MSI_OUT" "$WXS_OBJ" 2>&1 | tail -3

        echo "  OK: $MSI_OUT"
    else
        echo "  WiX not found; .exe built. Run on Windows with WiX to produce .msi."
    fi
done

echo "windows.sh: done"