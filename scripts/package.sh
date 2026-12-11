#!/usr/bin/env bash
# Reproducible source packaging (v0.1.x).
#
# Creates dist/rustfetch-<version>-src.tar.gz and dist/SHA256SUMS.
#
# The tarball MUST preserve empty directories: several test fixtures are
# empty by design (proc/0, proc/1, proc/self, snap/<app>,
# var/lib/pacman/local/<pkg>, var/lib/flatpak/app/<app>) and dropping them
# makes `cargo test` fail from the extracted tree (regression fixed 2026-12-10).
#
# Exclusions mirror .gitignore plus local build artefacts, so the tarball is
# buildable out of the box: extract, `cargo test`, everything passes.
#
# Usage: scripts/package.sh [--test]
#   --test  additionally run the full test suite inside the extracted tree.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
NAME="rustfetch-${VERSION}"
STAGE="$(mktemp -d "${TMPDIR:-/tmp}/rustfetch-package.XXXXXX")"
ROOT="$PWD"
TARBALL="${ROOT}/dist/${NAME}-src.tar.gz"
trap 'rm -rf "$STAGE"' EXIT

mkdir -p "$STAGE/$NAME" dist

# tar-to-tar copy keeps empty directories (unlike find|tar or git archive
# pipelines, which drop them) and supports the same exclude syntax as the
# self-verification diff below.
tar cf - \
    --exclude=./target \
    --exclude=./reference \
    --exclude=./build-upstream \
    --exclude=./build-upstream.log \
    --exclude=./dist \
    --exclude=./.git \
    --exclude=./.toolchain \
    --exclude=./fuzz/target \
    --exclude=./fuzz/Cargo.lock \
    --exclude='*.swp' \
    . | ( cd "$STAGE/$NAME" && tar xf - )

( cd "$STAGE" && tar czf "$TARBALL" "$NAME" )

# ZIP archive of the same content (some users prefer zip; keeps the same
# top-level directory and, like tar, preserves empty fixture directories).
ZIPBALL="${ROOT}/dist/${NAME}-src.zip"
( cd "$STAGE" && zip -qr "$ZIPBALL" "$NAME" )

# Checksums are file-relative so `cd dist && sha256sum -c SHA256SUMS` works.
# Existing binary entries are preserved; src archive lines are refreshed.
[ -f dist/SHA256SUMS ] && grep -vE -- '-src\.(tar\.gz|zip)' dist/SHA256SUMS > dist/.sums.tmp || true
( cd dist && sha256sum "$NAME-src.tar.gz" "$NAME-src.zip" >> .sums.tmp )
mv dist/.sums.tmp dist/SHA256SUMS
( cd dist && sha256sum -c SHA256SUMS )

# Self-verification: nothing outside the archives may be required.
# tar and zip extract into SEPARATE directories: extracting both into one
# makes unzip prompt "replace?" on every file and block on stdin (hangs
# non-interactive sessions — fixed 2026-12-10). Stdin is closed (< /dev/null)
# so any future prompt fails loudly instead of blocking forever.
VERIFY="$STAGE/verify"
mkdir -p "$VERIFY/tar" "$VERIFY/zip"
tar xzf "$TARBALL" -C "$VERIFY/tar" < /dev/null
unzip -q "$ZIPBALL" -d "$VERIFY/zip" < /dev/null
EXCLUDES=(--exclude=target --exclude=reference --exclude=build-upstream
    --exclude=build-upstream.log --exclude=dist --exclude=.git
    --exclude=.toolchain --exclude='*.swp')
MISSING_TAR="$(diff -rq "$VERIFY/tar/$NAME" . "${EXCLUDES[@]}" | grep '^Only in' || true)"
MISSING_ZIP="$(diff -rq "$VERIFY/zip/$NAME" . "${EXCLUDES[@]}" | grep '^Only in' || true)"
# Both archives must contain exactly the same file set.
TAR_LIST="$(tar tzf "$TARBALL" | sed 's#/$##' | sort)"
ZIP_LIST="$(unzip -Z1 "$ZIPBALL" | sed 's#/$##' | sort)"
ARCH_DIFF="$(diff <(printf '%s\n' "$TAR_LIST") <(printf '%s\n' "$ZIP_LIST") || true)"
if [ -n "$MISSING_TAR" ] || [ -n "$MISSING_ZIP" ] || [ -n "$ARCH_DIFF" ]; then
    echo "package.sh: FAILED - archive content mismatch:" >&2
    [ -n "$MISSING_TAR" ] && echo "tar: $MISSING_TAR" >&2
    [ -n "$MISSING_ZIP" ] && echo "zip: $MISSING_ZIP" >&2
    [ -n "$ARCH_DIFF" ] && echo "$ARCH_DIFF" >&2
    exit 1
fi

if [ "${1:-}" = "--test" ]; then
    export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
    export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
    ( cd "$VERIFY/tar/$NAME" && cargo test )
fi

echo "package.sh: OK ($TARBALL $(du -h "$TARBALL" | cut -f1), $ZIPBALL $(du -h "$ZIPBALL" | cut -f1))"
