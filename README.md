# rustfetch

**f**ast**f**etch in **R**u**s**t — a fast, small and safe Linux system
information tool in the spirit of [fastfetch](https://github.com/fastfetch-cli/fastfetch).

A distribution logo next to OS, hardware and desktop details, printed before
your shell prompt. One static binary, zero runtime dependencies besides libc,
no network access, and JSON output for scripts.

```
       /\        z@c-6b1a75fc
      /  \       --------------
     /    \      OS: Debian GNU/Linux 13.4 (trixie) x86_64
    /  __  \     Kernel: Linux 5.10.134
   /  |  |  \    Uptime: 1 hour, 11 mins
  / __|  |__ \   Packages: 932 (dpkg)
 /_|      |__\   CPU: Intel(R) Xeon(R) (2) @ 3.20 GHz
                 Memory: 524.51 MiB / 4.06 GiB (13%)
```

## Why

fastfetch is excellent and written in C. rustfetch is an independent project that
follows fastfetch's behaviour (values verified against the fastfetch 2.72.0
oracle) while taking a different implementation path: safe Rust everywhere
except a small, audited `sys` layer, bounded reads on every untrusted file,
per-module panic guards, and timeouts around every potentially blocking probe.

## Install

No packaged release yet. Build from source:

```sh
cargo build --release
./target/release/rustfetch
```

Requirements: Linux, Rust stable (edition 2024). glibc and musl both work.

## Usage

```sh
rustfetch                              # default modules + distro logo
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
Windows, macOS, BSD, and Android have built-in logo artwork, but system
detection and information modules remain Linux-only.

## Benchmarks

Run `scripts/bench.sh`. On the reference container (2 vCPU, Debian 13):
rustfetch release binary ≈ 1.9 ms median wall time for the default structure,
stripped binary ≈ 1 MB, against the upstream C oracle on the same machine.
Numbers are machine-specific; measure before you trust them.

## Credits

- [fastfetch](https://github.com/fastfetch-cli/fastfetch) (MIT) — the
  behaviour reference; rustfetch is not affiliated with it.
- The Rust standard library and libc crate are the only dependencies.

## License

MIT — see [LICENSE](LICENSE). All ASCII logos in this repository are
original simplified artwork created for rustfetch (see [NOTICE](NOTICE)).
