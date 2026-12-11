# rustfetch

**f**ast**f**etch in **R**u**s**t — a fast, small and safe Linux system
information tool in the spirit of [fastfetch](https://github.com/fastfetch-cli/fastfetch).

A distribution logo next to OS, hardware and desktop details, printed before
your shell prompt. One static binary, zero runtime dependencies besides libc,
no network access, and JSON output for scripts.

```
       /\\        z@c-6b1a75fc
      /  \\       --------------
     /    \\      OS: Debian GNU/Linux 13.4 (trixie) x86_64
    /  __  \\     Kernel: Linux 5.10.134
   /  |  |  \\    Uptime: 1 hour, 11 mins
  / __|  |__ \\   Packages: 932 (dpkg)
 /_|      |__\\   CPU: Intel(R) Xeon(R) (2) @ 3.20 GHz
                 Memory: 524.51 MiB / 4.06 GiB (13%)
```

## Why

fastfetch is excellent and written in C. rustfetch is an independent project that
follows fastfetch's behaviour (values verified against the fastfetch 2.72.0
oracle) while taking a different implementation path: safe Rust everywhere
except a small, audited `sys` layer, bounded reads on every untrusted file,
per-module panic guards, and timeouts around every potentially blocking probe.

## Install

Build from source:

```sh
cargo build --locked --release
./target/release/rustfetch
```

Requirements: Linux, Rust stable (edition 2024). glibc and musl are supported.

## Usage

```sh
rustfetch                              # default modules + detected distro logo
rustfetch --format json                # machine-readable output
rustfetch -s "os:kernel:cpu:memory"    # choose and order modules
rustfetch -l arch                      # force a builtin logo
rustfetch -l windows                   # choose a cross-platform logo manually
rustfetch -l none                      # no logo
rustfetch --gen-config                 # write ~/.config/rustfetch/config.jsonc example
rustfetch --stat                       # per-module timings on stderr
rustfetch --pipe false > file          # keep colours when redirecting
```

Modules (29): `title separator os host kernel uptime packages shell display
de wm wmtheme theme icons font cursor terminal terminalfont cpu gpu memory
swap disk localip battery poweradapter locale break colors`.

Configuration lives at `$XDG_CONFIG_HOME/rustfetch/config.jsonc` (or
`~/.config/rustfetch/config.jsonc`) and is JSONC: comments and trailing commas
allowed, unknown keys rejected with line/column. See `docs/configuration.md`.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | success (even when a module found no data) |
| 1 | config or runtime error |
| 2 | invalid command line |

## Status and compatibility

See [COMPATIBILITY.md](COMPATIBILITY.md) for the per-module matrix
(supported / partial / missing) and every documented difference from
upstream. See [ROADMAP.md](ROADMAP.md) for features not included in version 1.
The information-detection runtime is Linux-only; some other OS families have
logo artwork for manual selection, but this does not add non-Linux detection.

## ASCII logo collection

The repository vendors the 534 `.txt` ASCII logo assets from the Fastfetch
`src/logo/ascii/` tree at the exact upstream revision recorded in [NOTICE](NOTICE).
The original directory hierarchy and artwork contents are preserved. Fastfetch's
MIT license is included at
[`THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt`](THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt).
The current automatic and `-l` built-in selection catalogue is a smaller,
explicitly maintained subset; the full vendored collection is shipped as data.

## Benchmarks

Run `scripts/bench.sh`. Performance figures are machine-specific; measure
before relying on them.

## Credits

- [Fastfetch](https://github.com/fastfetch-cli/fastfetch) (MIT) — behaviour
  reference and source of the vendored ASCII logo collection. rustfetch is
  independent and is not affiliated with or endorsed by Fastfetch.
- The Rust standard library and libc crate are the only runtime dependencies.

## License

RustFetch source code: MIT — see [LICENSE](LICENSE).
Third-party logo artwork: MIT — see [NOTICE](NOTICE) and
[THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt](THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt).
