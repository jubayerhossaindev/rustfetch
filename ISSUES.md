# ISSUES.md

| ID | Severity | Description | Root cause | Status | Evidence / next action |
| --- | --- | --- | --- | --- | --- |
| I-01 | Medium | Display module does not report refresh rate | DRM ioctl path is outside v1 | Partial / documented | COMPATIBILITY.md; consider a fixture-testable DRM/sysfs extension |
| I-02 | Low | GPU/Disk keys may lack upstream index suffixes on multi-device systems | Single-device test environment did not verify multiple-device key formatting | Open | Add multi-GPU and multi-disk fixtures |
| I-03 | Low | Pacman package output omits branch suffix | Pacman database branch metadata is not read | Open | Add fixture for local pacman database branch |
| I-04 | Low | GSettings fallback depends on recognized GNOME session | No direct dconf/gdbus fallback implemented | Open | Consider bounded subprocess-based backend |
| I-05 | Low | Disk createTime/volumeType can be absent on filesystems without statx birth time | Filesystem support for STATX_BTIME varies | Open / expected capability limit | Keep null/unsupported output documented |
| I-06 | Medium | CLI cannot manually select every one of the 534 vendored Fastfetch logos | builtin resolver currently contains 63 maintained names/aliases | Open | Generate a safe catalogue/alias index or extend lookup without weakening sanitization |

## Closed issues fixed during this task

- F-06 Source archive omitted empty test fixture directories — CI and archive verification now run `scripts/make_fixtures.sh`; source archive `--test` passes.
- F-07 Release checksum manifest path and tarball coverage — final package workflow builds and verifies SHA256SUMS.
- F-08 Debian package file permissions — `deb_test.sh` confirms files 0644/0755 and directories 0755.
- F-09 Source archive self-verification could prompt during ZIP extraction — tar and ZIP extraction use isolated verification folders and archive self-test passes.
- F-10 CI test jobs did not recreate empty test fixture directories — fixed by explicit fixture generation in Quality and MSRV jobs.
- F-11 Builtin logo render test required every logo to have dollar color slots — corrected to test both optional-slot and no-slot artwork; full suite passes.
- F-12 Dynamic logo loader only searched flat paths and did not reuse bounded user-logo sanitization — now supports letter subdirectories, legacy flat paths, installation-prefix paths, and bounded sanitized file loading.
- F-13 Package scripts used flat `src/logo/ascii/*.txt` glob and omitted nested Fastfetch art — unified recursive installation helper preserves 534 files byte-for-byte in tarball, DEB, RPM, and AppImage/macOS staging.
- F-14 AArch64 cross-link lacked C runtime startup files — added `libc6-dev-arm64-cross`; AArch64 GNU build and architecture check now pass.
- F-15 x86_64 musl link configuration was implicit — workflow now uses `musl-gcc` explicitly; static musl build and runtime smoke pass.
- F-16 RPM package script had malformed shell syntax and weak manifest handling — rewritten; `bash -n`, RPM build, architecture check and 534-logo/license manifest verification pass.
- F-17 Debian archive lacked explicit RustFetch LICENSE staging — now ships RustFetch LICENSE, NOTICE and Fastfetch MIT license; 40/40 Debian package checks pass.
