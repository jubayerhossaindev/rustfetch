# AGENTS.md — engineering rules for any agent working on rustfetch

Derived from the master prompt (sections 03-07). Read PROGRESS.md,
ISSUES.md, BLOCKERS.md and DECISIONS.md at session start; update them after
every task.

## The loop
1. SCAN: repo, TODOs, warnings, test results, ISSUES.md
2. IDENTIFY: bugs, edge cases, missing features, weak tests
3. ANALYZE: root cause only; symptom-patching forbidden
4. PLAN: change scope, risk, which test proves it
5. TEST FIRST when possible
6. IMPLEMENT: small, focused changes; no unrelated refactors
7. BUILD: zero errors, zero warnings
8. TEST: new tests, then the whole suite
9. VERIFY: run the real binary; compare against the upstream oracle
10. REVIEW the diff as if written by someone else
11. REGRESSION check
12. COMMIT one meaningful commit
13. REPEAT by priority

Priority: P0 broken build/crash/hang/leak/security, P1 wrong output or
missing "must" feature, P2 edge cases/compat/performance, P3 cleanliness.

## Status vocabulary
Planned < Implemented (code written) < Built (compiles) < Tested (tests
pass) < Verified (ran for real, compared with upstream). Never claim a
higher status than proven. Every success claim carries its command and a
summary of its output.

## Forbidden (never ask; write to BLOCKERS.md and move on)
- touching files outside the project, sudo/root on the host, system services
- git push, force push, history rewrite, tags, releases, crate publish
- runtime dependencies beyond libc
- scope changes without a DECISIONS.md entry
- reading secrets/tokens; sending any data off the machine
- killing other people's processes

## Commands
- Build/test: `cargo build`, `cargo test`
- Quality gate (before every commit): `./scripts/quality_gate.sh`
  (fmt --check, clippy -D warnings, tests, release build, three smoke runs)
- Differential vs upstream oracle: `./scripts/compare_upstream.sh`
  (oracle = `./build-upstream/fastfetch`, tag 2.72.0, commit 27b8f8bb)
- Benchmarks: `./scripts/bench.sh` (hyperfine if present, fallback loop)
- Containers/fuzzing: container-only; scripts print instructions when the
  engine is missing.

## unsafe and dependencies
- `unsafe` only inside `src/sys/`; every block has a SAFETY comment; the
  rest of the crate is `deny(unsafe_code)`.
- Runtime dependency: libc only. Fuzz targets (fuzz/) may use libfuzzer-sys
  on nightly, inside a container only.
- Production code: no unwrap()/expect()/unchecked indexing; panic =
  unwind so module boundaries can catch_unwind, but a panic is a bug.

## Architecture invariants
- args -> config -> module list -> Context -> detectors -> typed Entry ->
  renderer (text|JSON). Detectors never print; render never reads the
  filesystem; everything outside `src/sys` avoids libc.
- New module = one file in `src/modules/` + one registry line (see
  docs/adding-a-module.md).
- Test fixture roots: `Context::path()` must be used for every /proc and
  /sys read; never an absolute path. Test-only overrides: `RUSTFETCH_TEST_ROOT`
  (filesystem root), `RUSTFETCH_TEST_PID` (process walk start pid).
