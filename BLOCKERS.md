# BLOCKERS.md

## B-01 hyperfine benchmark tool unavailable
- Status: OPEN — non-blocking for CI and Linux package builds.
- hyperfine was not installed in the available working environment.
- \`scripts/bench.sh\` has a fallback timing loop; no benchmark-quality
  performance claim is made from that fallback.

## B-02 Docker/Podman unavailable
- Status: OPEN — multi-distribution container matrix not verified.
- Docker and Podman were unavailable in the working environment.
- GitHub Actions verified Linux target builds, x86_64 runtime smoke, and
  Debian/RPM package payloads; a four-distribution container matrix remains
  unverified.

## B-03 cargo-fuzz/nightly campaign not run
- Status: OPEN — fuzzing verification limit.
- Five fuzz targets exist under \`fuzz/fuzz_targets/\`.
- A sustained fuzz campaign requires nightly Rust and cargo-fuzz; it was not
  run in this workflow.

## B-04 CI unavailable because push was forbidden
- Status: RESOLVED — 2026-12-11.
- The CI workflow was rebuilt and run successfully on both PR and merged main.
- PR validation: https://github.com/jubayerhossaindev/rustfetch/actions/runs/48754285086
- Post-merge main validation: https://github.com/jubayerhossaindev/rustfetch/actions/runs/48755062543
- Both runs completed successfully, including quality, MSRV, three Linux
  target builds, two x86_64 runtime smoke jobs, package verification,
  checksums, and workflow artifact upload.

## B-05 AArch64 runtime emulation unavailable
- Status: PARTIALLY RESOLVED.
- AArch64 GNU release cross-build and ELF architecture check pass on GitHub
  Actions using \`gcc-aarch64-linux-gnu\` and \`libc6-dev-arm64-cross\`.
- AArch64 runtime execution remains unverified because QEMU user-mode
  emulation was not included in the workflow.

## B-06 AppImage/macOS release packaging not verified
- Status: OPEN.
- Packaging staging scripts were updated for the nested Fastfetch logo tree
  and license notices, but the successful workflow was Linux-only.
- Do not claim AppImage or macOS package release readiness until native build,
  payload and runtime checks are added.
