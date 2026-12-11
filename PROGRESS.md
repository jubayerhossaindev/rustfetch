# PROGRESS.md — rustfetch verified state

Updated: 2026-12-11

## Current phase

Phase 7 — CI, cross-target builds, runtime smoke tests, and Linux release packaging.
The production CI pipeline has completed successfully on the merged \`main\` branch.

## Main branch status

- Main commit: \`9e2e1eb5d14696a95981e3d3bf7b25bf623897b1\`
- Fastfetch import and production pipeline PR: [#1](https://github.com/jubayerhossaindev/rustfetch/pull/1) — merged 2026-12-11.
- Post-merge GitHub Actions run: [#48755062543](https://github.com/jubayerhossaindev/rustfetch/actions/runs/48755062543) — **completed successfully**.
- The tag-only GitHub Release job was skipped because no \`v*\` release tag was created. No GitHub Release is claimed.

## Quality gates

| Gate | Result | Evidence |
| --- | --- | --- |
| Deterministic test fixtures | PASS | \`bash scripts/make_fixtures.sh\` |
| Shell syntax | PASS | \`bash -n scripts/*.sh\` |
| Formatting | PASS | \`cargo fmt --all -- --check\` |
| Clippy | PASS | \`cargo clippy --locked --all-targets -- -D warnings\` |
| Full test suite | PASS | 125 passed, 0 failed |
| Declared MSRV | PASS | Rust 1.85.0; \`cargo check --locked --all-targets\` |
| Native release build | PASS | x86_64 GNU |
| Native smoke tests | PASS | version, help, text, JSON, invalid-argument exit code, broken pipe |

### Test breakdown

| Suite | Passed |
| --- | ---: |
| Library/unit tests | 52 |
| CLI integration | 14 |
| Config integration | 10 |
| Format integration | 6 |
| Module integration | 24 |
| Render integration | 9 |
| Security integration | 10 |
| **Total** | **125** |

## Cross-target and runtime verification

| Target | Release build | Architecture check | Runtime smoke |
| --- | --- | --- | --- |
| x86_64-unknown-linux-gnu | PASS | PASS | PASS |
| x86_64-unknown-linux-musl | PASS | PASS | PASS |
| aarch64-unknown-linux-gnu | PASS | PASS | Not run — QEMU runtime unavailable |

The AArch64 cross-link uses \`gcc-aarch64-linux-gnu\` and the matching
\`libc6-dev-arm64-cross\` sysroot. The x86_64 musl build explicitly uses
\`musl-gcc\`.

## Linux release packaging verification

| Package / check | Result |
| --- | --- |
| Source .tar.gz + .zip self-verification | PASS |
| Linux static binary tarball | PASS |
| Debian .deb build | PASS |
| Debian package checks | 40/40 PASS |
| Debian payload: all 534 logos | PASS — byte-identical to source |
| Debian RustFetch and Fastfetch MIT licenses | PASS |
| RPM build | PASS |
| RPM architecture and 534-logo/license manifest | PASS |
| Final SHA256 manifest | PASS |
| Upload of verified Linux release artifacts | PASS |

The same source/build/runtime/package gates were repeated on the merged main
commit in run #48755062543. The PR run #48754285086 also uploaded these
verified artifacts:

- \`rustfetch-x86_64-unknown-linux-gnu\`
- \`rustfetch-x86_64-unknown-linux-musl\`
- \`rustfetch-aarch64-unknown-linux-gnu\`
- \`linux-release-artifacts\` (source archives, Linux binary tarball, .deb,
  .rpm and SHA256 manifest)

Artifacts are downloadable from the linked Actions runs. They are workflow
artifacts, not a tagged GitHub Release.

## Fastfetch ASCII collection

- 534 upstream \`.txt\` files are vendored in the original nested directory layout.
- Source repository: https://github.com/fastfetch-cli/fastfetch
- Source commit: \`32105b24a27947cd44998cbc6773df2db4f19fc5\`
- Byte-for-byte import verification: 534/534 PASS.
- Upstream MIT license: \`THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt\`.
- Packaging uses \`scripts/install-logos.sh\` to verify count and bytes.
- The CLI builtin \`-l\` catalogue is still a smaller maintained subset of 63
  names/aliases. The remaining vendored logos are shipped as data but are not
  yet all individually selectable via CLI name (tracked as I-06).

## Remaining verification limits / open work

- AArch64 binary was cross-built and architecture-checked, but not executed;
  QEMU user-mode runtime testing was not part of the workflow.
- Multi-distro container install/runtime tests were not run; Docker/Podman
  were unavailable in the working environment.
- cargo-fuzz/nightly fuzz campaigns were not run.
- hyperfine benchmark runs were not performed; no benchmark claim is based on
  the fallback timing loop.
- AppImage and macOS packages were not built by this Linux CI run and are not
  claimed verified.
- Product compatibility issues I-02 to I-06 remain tracked in ISSUES.md.

## Next action

Extend the CLI logo catalogue if full manual selection of all 534 logos is
required, then add QEMU/container/fuzz jobs when supported runners are available.
