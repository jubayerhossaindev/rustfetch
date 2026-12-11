# BLOCKERS.md

## B-01 hyperfine unavailable in sandbox
- সমস্যা: benchmark tool hyperfine স্যান্ডবক্সে নেই, ইনস্টলের কোনো নিরাপদ পথ নেই।
- চেষ্টা: binary download এড়িয়ে গেছি (host-এ package install নিষিদ্ধ)।
- কী লাগবে: hyperfine binary বা `cargo install hyperfine` (nightly-free)।
- যাচাই: `scripts/bench.sh` hyperfine পেলে স্বয়ংক্রিয়ভাবে ব্যবহার করে;
  fallback timing loop ব্যবহার করেছি — সংখ্যা নিচে DECISIONS/benchmark রিপোর্টে।

## B-02 docker/podman unavailable
- সমস্যা: ৪টি distro container-এ install+run যাচাই (DoD) চালানো যায়নি।
- চেষ্টা: `docker --version`, `podman --version` — দুটোই অনুপস্থিত।
- কী লাগবে: container engine; অথবা CI runner (GitHub Actions)।
- যাচাই: `./scripts/containers.sh` — engine পেলে ৪ image-এ চালাবে।
  musl static binary তৈরি করা হয়েছে যাতে container টেস্ট সহজ হয়।

## B-03 cargo-fuzz/nightly unavailable
- সমস্যা: fuzz target চালানো যায়নি (nightly + libfuzzer-sys লাগে)।
- চেষ্টা: stable toolchain-এ cargo-fuzz বাদ; host-এ nightly ইনস্টল নিষিদ্ধ নয়
  কিন্তু সময়/নেটওয়ার্ক বাজেটে ঝুঁকিপূর্ণ — container-first নিয়ম মানা হয়েছে।
- কী লাগবে: nightly toolchain + `cargo install cargo-fuzz`, তারপর
  `./scripts/fuzz.sh 600` (প্রতি target অন্তত 10 মিনিট)।
- যাচাই: fuzz/fuzz_targets/ ৫টি target প্রস্তুত।

## B-04 CI cannot run (push forbidden)
- সমস্যা: master prompt git push নিষেধ করেছে, তাই GitHub Actions চলেনি।
- কী লাগবে: push করলেই fmt/clippy/test/4 cross targets/4 containers চলবে।
- যাচাই: `.github/workflows/ci.yml` — status: Implemented (Verified নয়)।

## B-05 aarch64 QEMU run unavailable
- সমস্যা: aarch64 cross build করা গেছে (linker লাগে না, libc pure-Rust);
  কিন্তু QEMU user-mode emulation sandbox-এ অনুপস্থিত — binary চালিয়ে যাচাই নেই।
- যাচাই: `file target/aarch64-*/release/rustfetch` — ELF aarch64 ✓; runtime test
  QEMU-তে করতে হবে।
