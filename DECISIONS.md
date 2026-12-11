# DECISIONS.md

প্রতিটি সিদ্ধান্ত: প্রেক্ষাপট, বিকল্প, সিদ্ধান্ত, কারণ, ফল ও সীমাবদ্ধতা।

## D-01 Upstream pin ও oracle build
- Master prompt-এর upstream oracle tag 2.72.0, commit
  \`27b8f8bb21f19241b7b68f79af49f35ad61f4edc\` pin করা হয়েছে।
- Reference source local/reference-only; RustFetch-এ oracle source vendored নয়।

## D-02 Locale ক্রম upstream অনুযায়ী
- Locale order: LC_ALL, তারপর LANG, শেষে C locale।

## D-03 Display module: v1-তে sysfs
- Fixture-testable sysfs path ব্যবহার করা হয়েছে; refresh-rate-এর DRM ioctl
  path v1-তে বাদ। COMPATIBILITY.md-তে সীমাবদ্ধতা নথিভুক্ত।

## D-04 Disk module upstream physical-device rules অনুসরণ করে
- Mount filtering, dedupe ও filesystem-specific behavior upstream-এর
  পর্যবেক্ষিত output-এর সঙ্গে মিলিয়ে রাখা হয়েছে।

## D-05 JSON result shape upstream অনুযায়ী
- Module JSON field name/type Fastfetch 2.72.0 oracle-এর সঙ্গে যাচাই করা হয়েছে,
  যেখানে environment তা সম্ভব করেছে।

## D-06 Fastfetch ASCII collection vendoring and attribution
- Context: RustFetch-এর আগের ছোট logo set user-এর 534-item 1:1 import
  requirement পূরণ করছিল না।
- Decision: Fastfetch \`src/logo/ascii/\` tree-এর 534 \`.txt\` artwork file
  byte-for-byte কপি করা; nested directory structure অপরিবর্তিত রাখা।
- Source: https://github.com/fastfetch-cli/fastfetch
- Source commit: \`32105b24a27947cd44998cbc6773df2db4f19fc5\`.
- Evidence: blob SHA equality and 534/534 byte-for-byte GitHub Actions check.
- Licensing: \`THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt\`-এ upstream MIT license;
  NOTICE এবং README-তে credit এবং independence clarification.
- Limit: CLI builtin resolver-এ 63টি maintained name/alias আছে; সম্পূর্ণ
  534-item catalogue এখনো \`-l\` দিয়ে individually selectable নয় (I-06).

## D-07 Subprocess execution fixed-argv ও bounded
- Shell injection এবং hangs এড়াতে fixed argv subprocess এবং explicit timeout
  রাখা হয়েছে।

## D-08 Per-module panic containment
- Module boundary-তে panic containment রাখা হয়েছে; panic নিজেই defect হিসেবে
  গণ্য এবং root cause fix করা উচিত।

## D-09 Rust edition ও dependency state
- Edition 2024, declared Rust 1.85 MSRV, Cargo.lock এবং libc-কে একমাত্র
  runtime crate dependency হিসেবে রাখা হয়েছে।

## D-10 বাংলায় রিপোর্ট, English source/docs
- User-facing reports বাংলা; source/documentation English convention অনুসরণ করে।

## D-11 GitHub Actions security/job boundaries
- Global workflow contents permission read-only; tag release job ছাড়া
  write permission নেই।
- Third-party GitHub Actions immutable full commit SHA দিয়ে pin করা।
- Quality/MSRV, target builds, downloaded-binary smoke, package verification
  এবং tag-only Release publish আলাদা jobs।
- Per-ref concurrency cancellation ও job timeouts রাখা হয়েছে।

## D-12 Reproducible fixtures and release package integrity
- Git empty directory track করে না; প্রতিটি test job-এ
  \`scripts/make_fixtures.sh\` চালাতে হবে।
- Cargo checks-এর আগে \`bash -n scripts/*.sh\` চালানো হয়।
- \`scripts/install-logos.sh\` nested 534-file artwork tree count ও bytes verify করে।
- Debian package gate 40 checks চালায়; RPM gate architecture এবং complete
  logo/license manifest পরীক্ষা করে।
- Linux release artifact upload-এর আগে SHA-256 manifest তৈরি ও verify করা হয়।

## D-13 Dynamic logo loader handles nested vendored paths
- Legacy flat custom logo path সমর্থিত রেখেই Fastfetch letter-directory layout
  resolution যোগ করা হয়েছে।
- Dynamic artwork load bounded read ও terminal-control sanitization reuse করে।
- Portable AppDir installation prefix থেকে share data resolve করা হয়।
