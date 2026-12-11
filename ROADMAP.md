# ROADMAP — what version 1 does NOT include (by design)

Master prompt section 11.4 fixes the v1 scope. Everything below is out of
scope for 0.1.x and must not be built until this file changes.

## Out of scope for version 1
- **Cross-platform detection (Windows, macOS, BSD, Android, Haiku,
  Solaris/illumos, AIX, DOS, Plan 9)** — system information modules remain
  Linux-only. Built-in logo artwork for common OS families can be selected
  manually with `--logo`.
- **Image logos** (kitty graphics protocol, sixel, chafa) — text logos only.
- **Watch mode** (`--watch`) — single-shot only.
- **Lua format scripts** — the format engine supports the placeholder
  subset documented in docs/configuration.md; Lua is intentionally absent
  (missing features are listed in COMPATIBILITY.md).
- **Public IP / weather / any network module** — rustfetch never opens a network
  connection (NFR-03).
- **Command / custom modules** — no shell-out modules for security.
- **GPU vendor SDKs** (NVML, Vulkan, OpenGL, OpenCL) — sysfs + pci.ids only.
- **CPU temperature alerts / sensors beyond hwmon cpu class**.

## Later, in rough priority order
1. DRM ioctl display path (resolution + refresh without sysfs fallback).
2. Desktop-environment version detection for KDE/Xfce/MATE/Cinnamon.
3. shell --version caching to make the shell module faster.
4. Config-file include/merge and preset library.
5. `--format json` field additions tracked against future upstream tags.
6. Packaged releases (crate, distro packages) after the DoD is fully met.

## Non-goals forever
- Network requests at runtime.
- Any dependency beyond libc for the runtime binary.
- Copying GPL code (retch and other GPL fetch tools stay reference-only).
