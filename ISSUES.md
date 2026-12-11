# ISSUES.md

| ID | Severity | Description | Root cause | Status | Evidence / next action |
| --- | --- | --- | --- | --- | --- |
| I-01 | Medium | Display module refresh rate দেয় না | DRM ioctl path v1-তে বাদ | Partial / documented | COMPATIBILITY.md; future sysfs/DRM extension |
| I-02 | Low | Multi-GPU/Disk key-তে upstream index suffix নাও থাকতে পারে | Single-device environment-এ multi-device rule যাচাই হয়নি | Open | Multi-GPU/Disk fixture যোগ |
| I-03 | Low | Pacman output branch suffix বাদ দেয় | Pacman local database branch metadata পড়া হয় না | Open | Pacman fixture যোগ |
| I-04 | Low | GSettings fallback GNOME session detection-এর ওপর নির্ভরশীল | Direct dconf/gdbus fallback নেই | Open | Bounded subprocess backend বিবেচনা |
| I-05 | Low | Filesystem support না থাকলে disk createTime/volumeType খালি থাকে | STATX_BTIME filesystem-ভেদে ভিন্ন | Open / capability limit | Unsupported/null behavior document |
| I-06 | Medium | সব 534 vendored logo CLI \`-l\` দিয়ে select করা যায় না | Builtin resolver 63টি name/alias প্রকাশ করে | Open | Safe generated name/alias catalogue যোগ, sanitization বজায় রেখে |

## Closed issues fixed during CI and packaging hardening

- F-06 Empty fixture directories source archive-এ হারিয়ে যেত: quality/MSRV/package
  job-এ \`scripts/make_fixtures.sh\` দিয়ে পুনর্গঠন; source archive self-test PASS.
- F-07 Release manifest path/checksum coverage: package workflow SHA256SUMS
  তৈরি ও যাচাই করে।
- F-08 Debian file permissions: Debian test এখন 0644/0755 file modes এবং
  0755 directory modes enforce করে।
- F-09 Source archive self-verification extraction prompt/hang: tar/zip
  আলাদা extraction directory-তে verify করা হয়।
- F-10 CI test fixtures missing: Quality ও MSRV jobs-এ explicit fixture
  generation যোগ।
- F-11 Logo render test সব logo-তে dollar color slot বাধ্যতামূলক করেছিল:
  optional-slot ও no-slot artwork দুটোই test হয়।
- F-12 Dynamic logo loader শুধু flat path search করত: nested letter
  directory, legacy flat path, install-prefix path, bounded sanitized read যোগ।
- F-13 Package script flat glob-এ 534 nested logos বাদ পড়ত: recursive
  installer helper দিয়ে tarball, DEB, RPM এবং AppImage/macOS staging update।
- F-14 AArch64 cross-link-এ startup file missing: \`libc6-dev-arm64-cross\`
  যোগ; AArch64 GNU build ও architecture check PASS।
- F-15 x86_64 musl linker implicit ছিল: workflow-তে \`musl-gcc\` explicit।
- F-16 RPM script syntax/manifest fragile ছিল: script rewrite; RPM build,
  architecture check, 534-logo/license manifest PASS।
- F-17 Debian package-এ RustFetch LICENSE staging অনুপস্থিত ছিল:
  RustFetch LICENSE, NOTICE ও Fastfetch MIT license অন্তর্ভুক্ত; Debian
  package checks 40/40 PASS।
