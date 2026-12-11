# PROGRESS.md — rustfetch state file

## বর্তমান Phase
Phase 7 (Full Audit) — Phase 0-6 সম্পন্ন; চূড়ান্ত audit ও packaging চলছে।

## শেষ হওয়া কাজ (অবস্থা ও প্রমাণসহ)

| কাজ | অবস্থা | প্রমাণ |
| --- | --- | --- |
| Preflight (section 10) | Verified | `uname -a`: Debian 13, 5.10.134, x86_64; rustc 1.100.1 stable; git 2.47.3; network চালু; cmake/docker/hyperfine/strace নেই → BLOCKERS.md |
| Upstream pin | Verified | `git rev-parse HEAD` (reference/): `27b8f8bb21f19241b7b68f79af49f35ad61f4edc` = tag 2.72.0; push URL DISABLED |
| Upstream oracle build | Verified | `make -C build-upstream` → `BUILD_OK`; oracle binary চালু হয় |
| ২৯টি module detection | Verified | `scripts/compare_upstream.sh` → "29/29 module JSON shapes match"; text output line-by-line diff = semantic identical (timing ভিন্ন) |
| CLI (FR-01..FR-12 এর v1 subset) | Tested | tests/cli.rs 14 tests; FR-12 completion+man Implemented |
| JSONC parser + schema | Tested | tests/config.rs 10 tests; line/column সহ error |
| Format engine | Tested | unit + tests/format.rs; `{name}`, `{?}{/}`, `{{`, warning নিয়ম |
| Renderer | Tested | tests/render.rs; logo merge, stacked, NO_COLOR, --pipe, SIGPIPE→0 |
| Logo catalog | Implemented (build/test pending) | 534 unique named assets; 57 curated entries + 477 generated compile-time entries; per-logo palettes; ASCII-safe offline embedding |
| Security hardening | Tested | tests/security.rs 10 tests; escape sanitize, FIFO refusal, bounded reads, env -i run |
| Quality gate | Verified | `cargo fmt --check` + `cargo clippy --all-targets -- -D warnings` + `cargo test` (109 passed) + release build + 3 smoke runs — সব পাস |
| CI file | Implemented | .github/workflows/ci.yml (fmt/clippy/test/4 cross targets/4 containers) — push নিষেধ তাই চালানো যায়নি |
| Fuzz targets | Implemented | fuzz/fuzz_targets 5টি; cargo-fuzz/nightly container-এ চালাতে হবে → BLOCKERS.md |
| Release packaging | Verified | `scripts/package.sh --test` → tarball extract করে 109/109 test পাস; `scripts/deb.sh` → `dpkg-deb --contents` OK, packaged binary run = text+JSON output ঠিক, md5sums ALL OK; `dist/SHA256SUMS` = `sha256sum -c` 6/6 OK |
| .deb verification battery | Verified | `scripts/deb_test.sh` → 35/35 PASS: dpkg-deb info/contents/tar, ar layout, control fields, md5sums vs data, modes 0644/0755, binary byte-identity with musl artifact, static-pie, text/JSON/exit codes/env -i/SIGPIPE/NO_COLOR। root-নির্ভর ধাপ (dpkg -i) নেই — এই প্যাকেজে maintainer script-ই নেই |

## Logo collection refresh (2026-12-12)

- Replaced the temporary generic-monogram experiment with the 534 individually named distro/OS artwork files.
- Removed six builtin entries that reused the generic unknown logo.
- Added 477 generated compile-time builtin entries alongside 57 curated entries.
- Added per-logo nine-slot palette data from Fastfetch's pinned builtin definitions.
- Added build-time ASCII conversion and full-coverage/unique-art validation.
- Split the duplicate Elbrus and OS Elbrus variants with a distinct wordmark treatment.
- Source changes are on a feature branch; build, tests and rendered-terminal review are still pending.

## চলমান কাজ
Release packaging সম্পন্ন: src tarball+zip (self-sufficient), amd64 .deb, checksums। বাকি: Full Audit #1/#2 + চূড়ান্ত রিপোর্ট (section 31)।

## ঠিক পরের কাজ (একটি স্পষ্ট বাক্য)
Section 29 checklist দিয়ে Full Audit #1 চালানো (compare_upstream পুনঃচালন সহ)।

## Test summary (latest run)
```
lib tests:            46 passed
cli integration:      14 passed
config integration:   10 passed
format integration:    6 passed
modules integration:  24 passed
render integration:    9 passed
security integration: 10 passed
total:               109 passed, 0 failed, 0 ignored
```
