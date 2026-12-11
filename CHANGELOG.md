# Changelog

All notable changes to rustfetch are documented here. Format follows
Keep a Changelog; versioning follows SemVer.

## [0.1.0] - 2026-12-10

First development release. Scope: Linux (x86_64, aarch64), CLI only.

### Added
- 29 modules with JSON output shapes verified against the fastfetch 2.72.0
  oracle: title, separator, os, host, kernel, uptime, packages, shell,
  display, de, wm, wmtheme, theme, icons, font, cursor, terminal,
  terminalfont, cpu, gpu, memory, swap, disk, localip, battery,
  poweradapter, locale, break, colors.
- CLI: `-c/--config`, `-s/--structure`, `-l/--logo`, `--format text|json`,
  `--gen-config`, `--print-structure`, `--pipe true|false`, `--stat`,
  `--help`, `--version`; exit codes 0/1/2; unknown-option suggestions.
- JSONC config parser (comments, trailing commas, BOM, surrogate pairs,
  duplicate-key warnings, depth/size limits) with path + line + column on
  every validation error; schema rejects unknown keys and unknown modules.
- Format string engine: `{name}`, `{{`/`}}`, `{?name}...{?}`,
  `{/name}...{/}`; unknown placeholders pass through with a warning; output
  is never re-expanded.
- 63 builtin ASCII logos (original artwork) for popular Linux distributions
  and OS families, with readable names and `$1..$9` colour slots; user text
  logos with escape stripping and size limits.
- Renderer: logo beside info, stacked when narrow, NO_COLOR, `--pipe`,
  SIGPIPE-safe writes, terminal-width handling.
- Security: ANSI/C0/C1 sanitising of all detected strings, bounded reads on
  every untrusted file, FIFO/device refusal, fixed-argv subprocesses with
  deadlines, per-module catch_unwind, deny(unsafe_code) outside `src/sys`.
- Tests: 109 tests (unit, fixture, golden-shape, CLI, security) across four
  committed fixture scenarios; differential JSON shape test against the
  upstream oracle (29/29 module shapes match on the reference machine).
- Scripts: quality_gate.sh, bench.sh, compare_upstream.sh, containers.sh,
  fuzz.sh, make_fixtures.sh; fuzz targets for JSONC, format, os-release,
  mountinfo, EDID; CI workflow (fmt, clippy, tests, four cross targets,
  four distro containers); completions for bash/zsh/fish; man page.
- Packaging: scripts/package.sh (self-sufficient source tarball and zip —
  empty fixture directories preserved, self-verification diff, optional
  in-extract `cargo test`) and scripts/deb.sh (amd64 Debian package with
  static musl binary, man page, completions, DEP-5 copyright, md5sums).

### Fixed
- Builtin logo lookup now prefers canonical distro names over aliases, and
  every builtin logo includes a readable distribution or OS-family name.
- Source archive dropped 8 empty test-fixture directories, so `cargo test`
  failed from the extracted tree; packaging now preserves them and verifies
  the extract by diff and by the full test suite (109 tests pass).
- SHA256SUMS used repo-root-relative paths and omitted the source archive;
  checksums are file-relative now and cover every release asset.

### Known limitations
See COMPATIBILITY.md (display uses sysfs instead of DRM ioctls, DE/WM
versions partial) and BLOCKERS.md (hyperfine, containers, fuzzing not
available in the development sandbox).
