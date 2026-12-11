# Troubleshooting

## rustfetch exits with code 2
Invalid arguments. The message suggests the closest flag for typos
(`--logoo` -> did you mean `--logo`?). See `rustfetch --help`.

## rustfetch exits with code 1 and mentions a config file
The JSONC config failed to parse or validate. The error carries the key
path and line/column:
`error: unknown config key '...' (at $.modules[2].keyColor) (line 5, column 9)`.
Fix that location; remember trailing commas are allowed, duplicate keys
only warn. Test with `rustfetch -c <path> --print-structure` style invocations
or regenerate a known-good example: `rustfetch --gen-config /tmp/example.jsonc`.

## A module I expected is missing
Missing modules are hidden, not printed as errors (upstream behaviour).
Run `rustfetch --stat` — every module prints `ok` or `error: <reason>` there.
Common reasons: no desktop session (DE/WM/Theme), no battery, headless
(no Display), container without DMI (Host).

## Colours are missing in a pipe
That is deliberate: output is plain when stdout is not a tty and NO_COLOR
is honoured. Force colours with `rustfetch --pipe false > file`, or force plain
on a tty with `--pipe true`.

## The logo is wrong or ugly
`rustfetch -l <name>` selects a built-in logo for 63 popular Linux distributions,
desktop/server OSes, and legacy systems, including `ubuntu`, `arch`, `rocky`,
`nobara`, `windows`, `macos`, `android`, `freebsd`, `haiku`, and `chromeos`.
See shell completion for the full list.
Non-Linux logos can be selected manually; automatic system detection remains
Linux-only. Use `rustfetch -l none` or your own text file: `rustfetch -l ./logo.txt`
(colour slots `$1..$9`, `$$` for a literal dollar sign, 128 KiB cap).

## Numbers look slightly different from fastfetch
rustfetch matches fastfetch 2.72.0 formatting (IEC units, two decimals,
nearest-minute uptime). Differences that remain are documented in
COMPATIBILITY.md. Verify on your machine with
`scripts/compare_upstream.sh` (needs the upstream oracle build).

## rustfetch feels slow
`rustfetch --stat` shows per-module timings. The slow group (packages, shell,
disk) runs in parallel; if a network mount is dead, disk probes time out
after 700 ms. A released binary (`cargo build --release`) is several times
faster than a debug build — always benchmark release.

## JSON output
`rustfetch --format json` is a single JSON array, no logo, no colour codes.
Modules without data emit `"result": []` (battery, swap, poweradapter) or
an `"error"` object exactly like upstream. Validate with
`rustfetch --format json | python3 -m json.tool`.
