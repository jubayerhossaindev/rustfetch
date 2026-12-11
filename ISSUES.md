# ISSUES.md

| ID | Severity | বিবরণ | Root cause | অবস্থা | প্রমাণ |
| --- | --- | --- | --- | --- | --- |
| I-01 | Medium | display module এ refresh rate দেয় না (sysfs modes-এ refresh নেই) | DRM ioctl path v1-তে বাদ (DECISIONS.md D-03) | won't-fix (v1) | COMPATIBILITY.md display সারি |
| I-02 | Low | একাধিক GPU/Disk-এ key সব সময় "GPU"/"Disk (mp)" — upstream index suffix (GPU2) মিল নাও হতে পারে | upstream key rule যাচাই করা হয়নি (এক GPU machine) | open | gpu.rs key_override |
| I-03 | Low | packages-এ pacman branch suffix `[branch]` দেখায় না | mountinfo-based pacman db path পড়া হয় না v1-এ | open | packages.rs |
| I-04 | Low | gsettings fallback শুধু GNOME session চিনলে চলে | dconf/gdbus direct call করা হয়নি (subprocess timeout বাঁধাই ভরসা) | open | gtk.rs |
| I-05 | Low | rustfetch binary-র disk module overlay root-এ `/` দেখায়, upstream-ও দেখায় — তবে volumeType createTime খালি যেতে পারে যদি FS statx btime না দেয় | statx STATX_BTIME support FS-ভেদে ভিন্ন | open | disk.rs createTime |

Closed issues (fixed during development):
- F-01 home path double-prefix (fixtures) — fixed via Context::resolve_home.
- F-02 /proc/pid/stat comm-with-parens parse — fixed (first '(' to last ')').
- F-03 logo loader sanitized after $-pass leaving "[31m" text — fixed order.
- F-04 JSONC duplicate keys kept first value — fixed last-wins.
- F-05 uptime rounding mismatch (90s) — fixed to upstream nearest-minute rule.
- F-06 src tarball dropped 8 empty fixture dirs (proc/0, proc/1, proc/self, snap/<app>, pacman/local/<pkg>, flatpak/app/<app>) — extract করে `cargo test` চালালে packages_counts_and_order FAILED; fixed via scripts/package.sh (tar-to-tar copy preserves empty dirs + self-verify diff + --test mode); প্রমাণ: package.sh --test → 109/109 pass.
- F-07 SHA256SUMS paths repo-root-relative (dist/) এবং src.tar.gz hash manifest-এ অনুপস্থিত — `cd dist && sha256sum -c` ব্যর্থ হতো; fixed file-relative + tarball/deb entries যোগ; প্রমাণ: `sha256sum -c` 6/6 OK.
- F-08 .deb-তে copyright/changelog.gz/rustfetch.1.gz mode 664 (group-writable) — sandbox umask 002 gzip/heredoc ফাইলে লেগেছিল; deb.sh-এ umask 022 + সমস্ত data file mode normalize (644/755); প্রমাণ: `scripts/deb_test.sh` 35/35 PASS (এতে "all files 0644/0755" check যোগ হয়েছে)।
- F-09 package.sh self-verify tar+zip একই verify/ dir-এ extract করত → unzip "replace?" prompt session stdin ব্লক করত (non-interactive hang); fixed আলাদা tar//zip dir + `< /dev/null` guard; প্রমাণ: package.sh --test সম্পন্ন → 109/109।
