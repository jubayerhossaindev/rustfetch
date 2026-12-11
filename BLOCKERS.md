# BLOCKERS.md

## B-01 hyperfine benchmark tool unavailable
- Status: OPEN — non-blocking for CI and package builds.
- hyperfine is not installed in the available environment.
- `scripts/bench.sh` has a fallback timing loop; no benchmark-quality performance claim is made from that fallback.

## B-02 Docker/Podman unavailable
- Status: OPEN — distro container matrix not verified.
- `docker --version` and `podman --version` were unavailable in the original working environment.
- GitHub Actions has verified Linux build/runtime smoke and Debian/RPM package installation payloads, but has not run a four-distribution container matrix.

## B-03 cargo-fuzz/nightly campaign not run
- Status: OPEN — security verification limit.
- Five fuzz targets exist under `fuzz/fuzz_targets/`.
- A sustained fuzz campaign requires nightly Rust and cargo-fuzz; it was not run in this task.

## B-04 CI unavailable because push was forbidden
- Status: RESOLVED — 2026-12-11.
- The workflow was rebuilt and run successfully through GitHub Actions.
- Verified run: https://github.com/jubayerhossaindev/rustfetch/actions/runs/48754285086
- Result: success; quality, MSRV, three Linux target builds, two runtime smoke jobs, source archives, tarball, Debian, RPM, logo payload checks, checksums, and artifact upload all passed.

## B-05 AArch64 runtime emulation unavailable
- Status: PARTIALLY RESOLVED.
- AArch64 GNU release cross-build and ELF architecture check now pass on GitHub Actions using `gcc-aarch64-linux-gnu` and `libc6-dev-arm64-cross`.
- Runtime execution remains unverified because QEMU user-mode was not available in the CI job.
