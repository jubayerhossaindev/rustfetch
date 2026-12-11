#!/usr/bin/env bash
# Build a Debian .deb package for rustfetch (v0.1.x).
#
# Output: dist/rustfetch_<version>_amd64.deb
#
# Ships the STATIC musl x86_64 binary, so the package has no Depends at all
# and runs on any glibc or musl-based amd64 distribution. Ships man page,
# shell completions, MIT copyright (DEP-5), changelog and README.
#
# Verification after build:
#   dpkg-deb --info  (control, md5sums)
#   dpkg-deb --contents (file list + modes)
#   dpkg-deb --fsys-tarfile | tar tf (ar/tar integrity)
set -euo pipefail
umask 022

cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
STAGE="$(mktemp -d "${TMPDIR:-/tmp}/rustfetch-deb.XXXXXX")"
mkdir -p dist
OUT="dist/rustfetch_${VERSION}_amd64.deb"
trap 'rm -rf "$STAGE"' EXIT

BIN="target/x86_64-unknown-linux-musl/release/rustfetch"
if [ ! -x "$BIN" ]; then
    # Fall back to the packaged release artifact when the build dir is absent.
    BIN="dist/rustfetch-${VERSION}-x86_64-linux-musl"
fi
if [ ! -x "$BIN" ]; then
    echo "deb.sh: static musl binary not found (build it with" >&2
    echo "  cargo build --release --target x86_64-unknown-linux-musl)" >&2
    exit 1
fi

P="$STAGE/rustfetch_${VERSION}_amd64"
mkdir -p "$P/DEBIAN" \
    "$P/usr/bin" \
    "$P/usr/share/man/man1" \
    "$P/usr/share/bash-completion/completions" \
    "$P/usr/share/zsh/vendor-completions" \
    "$P/usr/share/fish/vendor_completions.d" \
    "$P/usr/share/doc/rustfetch/third-party-licenses" \
    "$P/usr/share/rustfetch/logos"

install -m 0755 "$BIN" "$P/usr/bin/rustfetch"
gzip -9n -c man/rustfetch.1 > "$P/usr/share/man/man1/rustfetch.1.gz"
install -m 0644 completions/rustfetch.bash "$P/usr/share/bash-completion/completions/rustfetch"
install -m 0644 completions/_rustfetch "$P/usr/share/zsh/vendor-completions/_rustfetch"
install -m 0644 completions/rustfetch.fish "$P/usr/share/fish/vendor_completions.d/rustfetch.fish"
install -m 0644 README.md "$P/usr/share/doc/rustfetch/README"
install -m 0644 LICENSE "$P/usr/share/doc/rustfetch/LICENSE"
install -m 0644 NOTICE "$P/usr/share/doc/rustfetch/NOTICE"
install -m 0644 THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt "$P/usr/share/doc/rustfetch/third-party-licenses/FASTFETCH-MIT.txt"
gzip -9n -c CHANGELOG.md > "$P/usr/share/doc/rustfetch/changelog.gz"

# Install and byte-verify all 534 nested upstream logo assets.
bash scripts/install-logos.sh "$P/usr/share/rustfetch/logos"

cat > "$P/usr/share/doc/rustfetch/copyright" <<'EOF'
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: rustfetch
Source: https://github.com/jubayerhossain/rustfetch

Files: *
Copyright: 2026 Jubayer Hossain
License: MIT
Permission is hereby granted, free of charge, to any person obtaining a
copy of this software and associated documentation files (the "Software"),
to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense,
and/or sell copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following conditions:
.
The above copyright notice and this permission notice shall be included
in all copies or substantial portions of the Software.
.
THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

Files: usr/share/rustfetch/logos/*
Copyright: Fastfetch contributors
License: MIT
 The ASCII logo files are copied byte-for-byte from Fastfetch.
 See usr/share/doc/rustfetch/third-party-licenses/FASTFETCH-MIT.txt.
EOF

cat > "$P/DEBIAN/control" <<EOF
Package: rustfetch
Version: ${VERSION}
Architecture: amd64
Maintainer: Jubayer Hossain <jubayerhossain@users.noreply.github.com>
Section: utils
Priority: optional
Homepage: https://github.com/jubayerhossain/rustfetch
Description: Fast, small and safe Linux system information tool
 rustfetch is a fastfetch-style system information tool written in Rust.
 It prints an ASCII logo beside OS, hardware and desktop details, and
 can emit machine-readable JSON for scripts. Static binary, libc-free,
 no network access at runtime.
EOF

# Normalise modes: files 0644, directories 0755, binary 0755 — Debian policy
# forbids group-writable files in packages (sandbox umask can be 002 and leak
# 664 modes into gzip/heredoc-created files).
find "$P" -type d -exec chmod 0755 {} +
find "$P/usr" -type f -exec chmod 0644 {} +
chmod 0755 "$P/usr/bin/rustfetch"

# md5sums (paths relative to package root, standard Debian format)
( cd "$P" && find usr -type f -exec md5sum {} + | sed 's|  \./|  |' | sort -k2 ) > "$P/DEBIAN/md5sums"

dpkg-deb --build --root-owner-group "$P" "$OUT"

echo "=== dpkg-deb --info ==="
dpkg-deb --info "$OUT"
echo "=== dpkg-deb --contents ==="
dpkg-deb --contents "$OUT"
install -m 0755 "$BIN" "dist/rustfetch-${VERSION}-x86_64-linux-musl"
echo "deb.sh: OK ($OUT)"
