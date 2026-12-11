# DECISIONS.md

Each decision records context, alternatives, choice, evidence, and known limits.

## D-01 Upstream pin and oracle build
- Pinned Fastfetch behavior oracle to tag 2.72.0, commit `27b8f8bb21f19241b7b68f79af49f35ad61f4edc`.
- Original oracle checkout remains a local/reference-only item; no oracle source is vendored into RustFetch.

## D-02 Locale order follows upstream
- Use LC_ALL, then LANG, then the C locale, matching the examined upstream behavior.

## D-03 Display module uses sysfs for v1
- Use fixture-testable sysfs data; DRM ioctl refresh-rate retrieval remains outside v1.
- Status remains partial in COMPATIBILITY.md.

## D-04 Disk module follows the upstream physical-device rules
- Keep the documented mount filtering, dedupe and filesystem-specific behavior.

## D-05 JSON result shapes follow upstream
- Module output types and field names are checked against the Fastfetch 2.72.0 oracle where the host environment allows.

## D-06 Vendor the Fastfetch ASCII collection with attribution
- Context: the original small RustFetch logo set was insufficient for the requested 1:1 collection replacement.
- Decision: replace the prior RustFetch ASCII assets with the 534 `.txt` files from Fastfetch `src/logo/ascii/`, preserving their exact contents and directory hierarchy.
- Upstream source: https://github.com/fastfetch-cli/fastfetch
- Pinned import source commit: `32105b24a27947cd44998cbc6773df2db4f19fc5` (dev ref at import time).
- Evidence: Git blob SHA equality and GitHub Actions byte-for-byte comparison for all 534 files.
- Licensing: preserve Fastfetch MIT text in `THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt`; `NOTICE` and README credit the source and state that RustFetch is independent.
- Limit: current CLI builtin resolver exposes a maintained subset of 63 names/aliases; the full art files are vendored and packaged.

## D-07 Subprocess execution is fixed-argv and time-bounded
- Keep shell execution out of the probe path; enforce explicit process timeouts.

## D-08 Per-module panic containment
- Catch module panics at the module boundary so one failed probe does not terminate the entire process.
- A panic remains a bug and should be fixed at the root cause.

## D-09 Rust 2024 and locked dependency state
- Keep edition 2024, the declared Rust 1.85 MSRV, Cargo.lock, and libc as the only runtime crate dependency.

## D-10 Bangla reporting, English source/docs
- User-facing reports are in Bangla; repository source and engineering documentation remain English unless a document already uses Bangla.

## D-11 GitHub Actions security and job boundaries
- Use least-privilege workflow permissions: read-only contents globally; write contents only for tag release publication.
- Pin third-party Actions to full commit SHAs.
- Separate quality/MSRV gates, target builds, artifact runtime smoke, Linux package verification, and tag-only GitHub Release publication.
- Use per-PR concurrency cancellation and job timeouts.

## D-12 Reproducible fixture and package verification
- Run `scripts/make_fixtures.sh` in every test job because Git does not preserve empty fixture directories.
- Run `bash -n scripts/*.sh` before cargo gates.
- Linux package installation uses `scripts/install-logos.sh` to preserve all nested upstream logo paths and byte-verify 534 files.
- Debian package verification covers 40 checks; RPM verification inspects its architecture and all 534 logo paths.
- Create and verify a SHA-256 manifest for uploaded Linux release artifacts.

## D-13 Dynamic logo loading supports the vendored hierarchy
- Keep legacy flat logo files supported while resolving the upstream letter-folder layout.
- Apply the same bounded read and terminal-control sanitization path used for explicit user logos.
- Resolve installation-prefix data paths for portable AppDir layouts.
