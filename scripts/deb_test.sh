#!/usr/bin/env bash
# Root-less verification battery for the built .deb (dist/rustfetch_<v>_amd64.deb).
#
# What CAN be verified without root: package metadata, md5sums, permissions,
# path layout, byte-identity of the shipped binary, and the real runtime
# behaviour of the packaged binary (text/JSON/exit codes/env -i/SIGPIPE).
# What needs root (dpkg -i, maintainer scripts) is listed at the end.
#
# Usage: scripts/deb_test.sh
set -uo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
DEB="dist/rustfetch_${VERSION}_amd64.deb"
PASS=0
FAIL=0
T="$(mktemp -d "${TMPDIR:-/tmp}/rustfetch-debtest.XXXXXX")"
trap 'rm -rf "$T"' EXIT

check() { # check <name> <cmd...>
    local name="$1"; shift
    if "$@" >/dev/null 2>&1; then
        echo "PASS  $name"; PASS=$((PASS+1))
    else
        echo "FAIL  $name"; FAIL=$((FAIL+1))
    fi
}

echo "== dpkg-deb structural checks ($DEB) =="
check "dpkg-deb --info exits 0"        dpkg-deb --info "$DEB"
check "dpkg-deb --contents exits 0"    dpkg-deb --contents "$DEB"
check "fsys tarfile is valid tar"      bash -c "dpkg-deb --fsys-tarfile '$DEB' | tar tf - >/dev/null"
check "ar has debian-binary first"     bash -c "[ \"\$(ar t '$DEB' | head -1)\" = debian-binary ]"

echo "== metadata =="
control_field() { dpkg-deb -f "$DEB" "$1"; }
check "Package=rustfetch"                 test "$(control_field Package)" = rustfetch
check "Version=$VERSION"             test "$(control_field Version)" = "$VERSION"
check "Architecture=amd64"           test "$(control_field Architecture)" = amd64
check "Section=utils"                test "$(control_field Section)" = utils
check "Maintainer non-empty"         test -n "$(control_field Maintainer)"
check "Description non-empty"        test -n "$(control_field Description)"

echo "== raw extract (dpkg-deb -R) =="
dpkg-deb -R "$DEB" "$T/root"
check "usr/bin/rustfetch exists"          test -x "$T/root/usr/bin/rustfetch"
check "man page present+gzip"        test -s "$T/root/usr/share/man/man1/rustfetch.1.gz" \
                                     && gzip -t "$T/root/usr/share/man/man1/rustfetch.1.gz"
check "man page has .TH header"      bash -c "zcat '$T/root/usr/share/man/man1/rustfetch.1.gz' | head -1 | grep -q '^\.TH'"
check "bash completion present"      test -s "$T/root/usr/share/bash-completion/completions/rustfetch"
check "zsh completion present"       test -s "$T/root/usr/share/zsh/vendor-completions/_rustfetch"
check "fish completion present"      test -s "$T/root/usr/share/fish/vendor_completions.d/rustfetch.fish"
check "copyright mentions MIT"       grep -qi "license: MIT" "$T/root/usr/share/doc/rustfetch/copyright"
check "RustFetch LICENSE present"     test -s "$T/root/usr/share/doc/rustfetch/LICENSE"
check "RustFetch NOTICE present"      test -s "$T/root/usr/share/doc/rustfetch/NOTICE"
check "Fastfetch MIT license present" test -s "$T/root/usr/share/doc/rustfetch/third-party-licenses/FASTFETCH-MIT.txt"
check "changelog.gz valid"           test -s "$T/root/usr/share/doc/rustfetch/changelog.gz" \
                                     && gzip -t "$T/root/usr/share/doc/rustfetch/changelog.gz"
check "md5sums present"              test -s "$T/root/DEBIAN/md5sums"

echo "== vendored ASCII logo collection =="
LOGO_COUNT="$(find "$T/root/usr/share/rustfetch/logos" -type f -name '*.txt' | wc -l | tr -d ' ')"
check "all 534 nested logos present" test "$LOGO_COUNT" = 534
LOGOS_OK=1
while IFS= read -r -d '' source_file; do
    relative_path="${source_file#src/logo/ascii/}"
    package_file="$T/root/usr/share/rustfetch/logos/$relative_path"
    if [ ! -f "$package_file" ] || ! cmp -s "$source_file" "$package_file"; then
        echo "      logo mismatch: $relative_path"; LOGOS_OK=0
    fi
done < <(find src/logo/ascii -type f -name '*.txt' -print0)
check "all packaged logos byte-identical to source" test "$LOGOS_OK" = 1

echo "== md5sums manifest vs data files =="
MD5_OK=1
while read -r sum path; do
    case "$path" in /*) path="${path#/}";; esac
    if [ "$(md5sum "$T/root/$path" | cut -d' ' -f1)" != "$sum" ]; then
        echo "      md5 MISMATCH: $path"; MD5_OK=0
    fi
done < "$T/root/DEBIAN/md5sums"
check "every md5sums entry matches"  test "$MD5_OK" = 1

echo "== permissions =="
check "binary mode 0755"             test "$(stat -c '%a' "$T/root/usr/bin/rustfetch")" = 755
MODES_OK=1
while IFS= read -r f; do
    m="$(stat -c '%a' "$f")"
    if [ "$m" != 644 ] && [ "$m" != 755 ]; then
        echo "      non-644/755 mode ($m): ${f#$T/root/}"; MODES_OK=0
    fi
done < <(find "$T/root/usr" -type f)
while IFS= read -r d; do
    m="$(stat -c '%a' "$d")"
    if [ "$m" != 755 ]; then
        echo "      non-755 dir mode ($m): ${d#$T/root/}"; MODES_OK=0
    fi
done < <(find "$T/root" -type d)
check "all files 0644/0755, all dirs 0755" test "$MODES_OK" = 1

echo "== binary identity =="
check "shipped binary == musl release artifact" \
    cmp -s "$T/root/usr/bin/rustfetch" "dist/rustfetch-${VERSION}-x86_64-linux-musl"
check "statically linked (no libc dep)" \
    bash -c "file '$T/root/usr/bin/rustfetch' | grep -q 'static-pie linked'"

echo "== packaged binary runtime behaviour =="
BIN="$T/root/usr/bin/rustfetch"
check "text output exits 0"          bash -c "'$BIN' >/dev/null"
check "text output shows OS entry"   bash -c "'$BIN' | grep -q 'OS: '"
check "JSON output exits 0"          bash -c "'$BIN' --format json >/dev/null"
check "JSON is valid JSON"           bash -c "'$BIN' --format json | python3 -m json.tool >/dev/null"
check "--version prints name"        bash -c "'$BIN' --version | grep -q rustfetch"
check "--help exits 0"               bash -c "'$BIN' --help >/dev/null"
check "unknown option exits 2"       bash -c "'$BIN' --bogus-option 2>/dev/null; test \$? = 2"
check "unknown option suggests"      bash -c "'$BIN' --bogus-option 2>&1 | grep -qi 'unknown option'"
check "env -i run survives"          env -i "$BIN" --format json >/dev/null 2>&1
check "NO_COLOR honoured"            bash -c "NO_COLOR=1 '$BIN' | head -5 | GREP_COLORS= grep -vP '\e\[' "
check "SIGPIPE | head -1 exits 0"    bash -c "'$BIN' | head -1 >/dev/null; test \${PIPESTATUS[0]} -eq 0"

echo
echo "RESULT: PASS=$PASS FAIL=$FAIL"
echo "not runnable here (root required): dpkg -i, dpkg --verify, maintainer"
echo "scripts, postinst — none are shipped by this package (no scripts dir)."
[ "$FAIL" = 0 ] && echo "deb_test: ALL CHECKS PASSED" || echo "deb_test: FAILURES PRESENT"
exit "$FAIL"
