# DECISIONS.md

প্রতিটি সিদ্ধান্ত: প্রেক্ষাপট, বিকল্প, সিদ্ধান্ত, কারণ, ফল ও সীমাবদ্ধতা।

## D-01 Upstream pin ও oracle build
- প্রেক্ষাপট: master prompt tag 2.72.0 (commit 27b8f8b) pin করতে বলেছে।
- বিকল্প: (a) নেটওয়ার্ক থেকে clone+build, (b) সন্ন্যাস — সন্ন্যাস মানে
  behavior অনুমান (নিষিদ্ধ)।
- সিদ্ধান্ত: `git clone --branch 2.72.0` → `reference/` (git-ignored, push
  URL DISABLED), cmake 3.31.6 portable tarball দিয়ে oracle build।
- প্রমাণ: `git rev-parse HEAD` = 27b8f8bb21f19241b7b68f79af49f35ad61f4edc
  (master prompt-এর দাবির সাথে হুবহু মিলেছে); `BUILD_OK` in build-upstream.log।
- সীমাবদ্ধতা: oracle এই এক machine-এ; desktop/hardware-heavy path যাচাই
  এখানে সম্ভব নয়।

## D-02 locale ক্রম upstream অনুযায়ী
- প্রেক্ষাপট: master prompt অনুমান করেছিল LC_ALL→LC_CTYPE→LANG।
- সিদ্ধান্ত: upstream source পড়ে প্রমাণিত ক্রম নেওয়া হয়েছে: LC_ALL → LANG →
  setlocale(LC_TIME) (reference/src/detection/locale/locale_linux.c); এখানে
  env-only → LC_ALL → LANG → "C"।
- ফল: oracle-এর সাথে output মেলে ("C")। DECISIONS হিসেবে নথিভুক্ত।

## D-03 display module: sysfs path, DRM ioctl বাদ (v1)
- প্রেক্ষাপট: upstream DRM ioctl (MODE_GETRESOURCES/EDID) ব্যবহার করে;
  sandbox headless (ls /sys/class/drm খালি) — ioctl path টেস্ট করার উপায় নেই।
- বিকল্প: (a) ioctl FFI লিখে untested রাখা, (b) sysfs mirror
  (status/modes/edid) + EDID parser — fixture-testable, container-safe।
- সিদ্ধান্ত: (b); refresh rate ও scale বাদ → COMPATIBILITY.md "partial"।
- ফল: connector/resolution/monitor-name/size কাজ করে; DRM ioctl ROADMAP-এ।

## D-04 disk module: upstream isPhysicalDevice হুবহু প্রতিলিপি
- প্রেক্ষাপট: প্রথম সংস্করণে fstype-list filter ভুল ছিল (tmpfs দেখাচ্ছিল,
  oracle দেখায় না)।
- সিদ্ধান্ত: upstream detection/disk/disk_linux.c-এর নিয়ম আক্ষরিকভাবে
  পুনর্বাসন: "/" সবসময়, "none" বাদ, 9p drvfs-only, zfs/sshfs রাখা,
  fsname /dev/ না হলে বাদ, loop/ram/fd বাদ, bedrock বাদ + hideFolders
  (/efi:/boot:/boot/*) + mountFrom-dedupe (subvolume) + volumeType +
  statx birth time।
- ফল: oracle-এর সাথে হুবহু মিল (overlay "/" only, "used/total (pct) - fs")।

## D-05 JSON result shape upstream অনুযায়ী
- সিদ্ধান্ত: প্রতিটি module-এর JSON field নাম/ক্রম/ধরন oracle JSON থেকে নেওয়া
  (OS: buildID..versionID; Kernel: architecture..pageSize; CPU nested
  cores/frequency; Disk bytes{free,total}/files{total,used}; LocalIp list;
  Swap/Battery/PowerAdapter `[]`; Locale scalar; Break/Separator/Colors
  "Unsupported for JSON format" error)।
- ফল: 29/29 shape match। সীমাবদ্ধতা: upstream swap-এ swap থাকলে কী আসে তা
  এই machine-এ যাচাই অসম্ভব (no swap)।

## D-06 নিজস্ব ASCII logo (upstream থেকে কপি নয়)
- প্রেক্ষাপট: upstream logo ফাইলগুলো ট্রেডমার্কযুক্ত আর্ট; master prompt
  copy-with-notice অনুমতি দেয়, তবে নেটওয়ার্ক ছাড়াও নিজে আঁকা সম্ভব।
- সিদ্ধান্ত: ১৫টি সরলীকৃত মৌলিক আর্ট (`$1..$9` রং slot সহ) + NOTICE-এ
  উৎস/অস্বীকৃতি।
- ফল: ট্রেডমার্কঝুঁকি কম; দুর্বলতা: দেখতে upstream-এর মতো হুবহু নয়।

## D-07 rpm/shell-version শুধু fixed-argv subprocess, timeout বাধ্যতামূলক
- কারণ: shell injection ও hang দুটোই untrusted-path ঝুঁকি (section 22)।
- সিদ্ধান্ত: subprocess.rs — spawn→poll→kill loop, 300ms-2s deadline; shell
  module 300ms, rpm 2s; fixture-root mode-এ rpm বাদ (deterministic tests)।

## D-08 catch_unwind + panic hook
- সিদ্ধান্ত: প্রতি module আবাসন `catch_unwind(AssertUnwindSafe)` → panic
  ModuleError::Unsupported হয়; binary panic hook বার্তা stderr-এ।
- কারণ: NFR-01 (কোনো input-এ panic নয়) — panic হলেও পুরো প্রক্রিয়া বাঁচে।

## D-09 rust-toolchain.toml + edition 2024
- সিদ্ধান্ত: stable 1.100.1, edition 2024, `panic = "unwind"`, lto fat,
  codegen-units 1, strip true। Cargo.lock commit করা।
- ফল: libc ছাড়া কোনো runtime dependency নেই (Cargo.toml প্রমাণ)।

## D-10 বাংলা রিপোর্ট, English code/docs
- কারণ: master prompt section 31 চূড়ান্ত রিপোর্ট বাংলায় চায়; খোলা উৎসের
  convention অনুযায়ী code/docs English।
