#!/usr/bin/env bash
# Build Linux binary .tar.gz release archives for rustfetch.
#
# Output:
#   dist/rustfetch-<version>-x86_64-unknown-linux-gnu.tar.gz
#   dist/rustfetch-<version>-x86_64-unknown-linux-musl.tar.gz
#   dist/rustfetch-<version>-aarch64-unknown-linux-gnu.tar.gz
#   dist/rustfetch-<version>-aarch64-unknown-linux-musl.tar.gz
#
# Each archive contains:
#   rustfetch-<version>/
#     bin/rustfetch            (stripped static binary)
#     share/man/man1/rustfetch.1.gz
#     share/bash-completion/completions/rustfetch
#     share/zsh/vendor-completions/_rustfetch
#     share/fish/vendor_completions.d/rustfetch.fish
#     share/doc/rustfetch/README
#     share/doc/rustfetch/LICENSE
#     share/doc/rustfetch/CHANGELOG
#     install.sh               (platform installer)
#     uninstall.sh             (platform uninstaller)
#
# Usage: scripts/tarball.sh [target...]
#   No args: build all supported Linux targets.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
NAME="rustfetch-${VERSION}"

TARGETS=("${@:-x86_64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-unknown-linux-gnu aarch64-unknown-linux-musl}")

export PATH="$HOME/.cargo/bin:$PATH"

mkdir -p dist

# Cross-linkers for GNU targets on aarch64
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER:-aarch64-linux-gnu-gcc}"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER:-aarch64-linux-gnu-gcc}"

for target in "${TARGETS[@]}"; do
    echo "== tarball: $target =="

    BIN="target/${target}/release/rustfetch"
    if [ ! -x "$BIN" ]; then
        echo "  building release binary for $target..."
        cargo build --release --target "$target" 2>&1 | tail -2
    fi
    if [ ! -x "$BIN" ]; then
        echo "  ERROR: binary not found at $BIN" >&2
        exit 1
    fi

    STAGE="$(mktemp -d "${TMPDIR:-/tmp}/rustfetch-tarball.XXXXXX")"
    trap 'rm -rf "$STAGE"' EXIT
    PKG="$STAGE/$NAME"

    mkdir -p "$PKG/bin" \
        "$PKG/usr/share/man/man1" \
        "$PKG/usr/share/bash-completion/completions" \
        "$PKG/usr/share/zsh/vendor-completions" \
        "$PKG/usr/share/fish/vendor_completions.d" \
        "$PKG/usr/share/doc/rustfetch" \
        "$PKG/usr/share/rustfetch/logos"

    install -m 0755 "$BIN" "$PKG/bin/rustfetch"
    gzip -9n -c man/rustfetch.1 > "$PKG/usr/share/man/man1/rustfetch.1.gz"
    install -m 0644 completions/rustfetch.bash "$PKG/usr/share/bash-completion/completions/rustfetch"
    install -m 0644 completions/_rustfetch "$PKG/usr/share/zsh/vendor-completions/_rustfetch"
    install -m 0644 completions/rustfetch.fish "$PKG/usr/share/fish/vendor_completions.d/rustfetch.fish"
    install -m 0644 README.md "$PKG/usr/share/doc/rustfetch/README"
    install -m 0644 LICENSE "$PKG/usr/share/doc/rustfetch/LICENSE"
    install -m 0644 NOTICE "$PKG/usr/share/doc/rustfetch/NOTICE"
    gzip -9n -c CHANGELOG.md > "$PKG/usr/share/doc/rustfetch/CHANGELOG.gz"
    mkdir -p "$PKG/usr/share/doc/rustfetch/third-party-licenses"
    install -m 0644 THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt "$PKG/usr/share/doc/rustfetch/third-party-licenses/FASTFETCH-MIT.txt"

    # Preserve the complete upstream letter-directory hierarchy.
    bash scripts/install-logos.sh "$PKG/usr/share/rustfetch/logos"

    # Installer script
    cat > "$PKG/install.sh" <<INSTALL_EOF
#!/usr/bin/env bash
# rustfetch installer for Linux ($target)
set -euo pipefail

VERSION="${VERSION}"
TARGET="${target}"
PREFIX="\${PREFIX:-/usr/local}"
BIN_DIR="\$PREFIX/bin"
MAN_DIR="\$PREFIX/share/man/man1"
LOGO_DIR="\$PREFIX/share/rustfetch/logos"
DOC_DIR="\$PREFIX/share/doc/rustfetch"
THIRD_PARTY_LICENSE_DIR="\$DOC_DIR/third-party-licenses"

echo "Installing rustfetch \$VERSION (\$TARGET) to \$PREFIX"

mkdir -p "\$BIN_DIR" "\$MAN_DIR" "\$LOGO_DIR" "\$THIRD_PARTY_LICENSE_DIR"

install -m 0755 bin/rustfetch "\$BIN_DIR/rustfetch"
install -m 0644 usr/share/man/man1/rustfetch.1.gz "\$MAN_DIR/rustfetch.1.gz"
install -m 0644 usr/share/doc/rustfetch/README "\$DOC_DIR/README"
install -m 0644 usr/share/doc/rustfetch/LICENSE "\$DOC_DIR/LICENSE"
install -m 0644 usr/share/doc/rustfetch/NOTICE "\$DOC_DIR/NOTICE"
install -m 0644 usr/share/doc/rustfetch/third-party-licenses/FASTFETCH-MIT.txt "\$THIRD_PARTY_LICENSE_DIR/FASTFETCH-MIT.txt"
cp -a usr/share/rustfetch/logos/. "\$LOGO_DIR/"

echo "rustfetch installed to \$BIN_DIR/rustfetch"
echo "Logo files installed to \$LOGO_DIR"
echo "Run: rustfetch --help"
INSTALL_EOF
    chmod 0755 "$PKG/install.sh"

    # Uninstaller script
    cat > "$PKG/uninstall.sh" <<UNINSTALL_EOF
#!/usr/bin/env bash
# rustfetch uninstaller for Linux
set -euo pipefail

PREFIX="\${PREFIX:-/usr/local}"
BIN_DIR="\$PREFIX/bin"
MAN_DIR="\$PREFIX/share/man/man1"
LOGO_DIR="\$PREFIX/share/rustfetch/logos"
DOC_DIR="\$PREFIX/share/doc/rustfetch"

echo "Uninstalling rustfetch from \$PREFIX"

rm -f "\$BIN_DIR/rustfetch"
rm -f "\$MAN_DIR/rustfetch" "\$MAN_DIR/rustfetch.1.gz"
rm -rf "\$LOGO_DIR" "\$DOC_DIR"

echo "rustfetch uninstalled"
UNINSTALL_EOF
    chmod 0755 "$PKG/uninstall.sh"

    # Fix permissions
    find "$PKG" -type d -exec chmod 0755 {} +
    find "$PKG" -type f -exec chmod 0644 {} +
    chmod 0755 "$PKG/bin/rustfetch" "$PKG/install.sh" "$PKG/uninstall.sh"

    OUT="$PWD/dist/rustfetch-${VERSION}-${target}.tar.gz"
    ( cd "$STAGE" && tar czf "$OUT" "$NAME" )
    echo "  OK: $OUT"
done

echo "tarball.sh: all archives built in dist/"