# COMPATIBILITY — rustfetch vs fastfetch 2.72.0

Reference: upstream tag `2.72.0`, commit `27b8f8bb21f19241b7b68f79af49f35ad61f4edc`,
pinned read-only in `reference/` and built as the oracle. Everything below
was verified on Debian 13 (container, x86_64, no desktop session): text
output diffed line-by-line, JSON compared field-by-field (29/29 module
shapes match on that machine).

Status: **supported** = matches upstream in the verified environment;
**partial** = works but with documented gaps; **missing** = intentionally
not implemented (see ROADMAP.md).

| Module | Status | Notes |
| --- | --- | --- |
| title | supported | JSON keys match (userId..cwd); host truncated at first dot |
| separator | supported | dashes = title width; custom string via format; unsupported in JSON like upstream |
| os | supported | Debian reads /etc/debian_version like upstream; JSON fields match |
| host | partial | DMI + device-tree + WSL marker; upstream's full Windows-on-WSL identity not implemented |
| kernel | supported | uname(2); JSON includes pageSize |
| uptime | supported | nearest-minute rounding, 100+ days "(!)"; JSON ms + bootTime |
| packages | partial | apk, dpkg, flatpak(-system/-user), pacman, rpm, snap in upstream order; pacman branch suffix not shown; rpm requires the rpm binary |
| shell | partial | process walk + passwd fallback + --version; JSON matches; shell-specific version parsing may miss exotic shells |
| display | partial | sysfs connectors + EDID name/size; **DRM ioctl path not implemented** (no refresh rate, no scale); upstream uses ioctls |
| de | partial | XDG env names + GNOME version from gnome-version.xml; KDE/Xfce/MATE/Cinnamon versions not fetched |
| wm | partial | known-WM process scan + Wayland/X11 suffix; displayserver-based upstream detection is broader |
| wmtheme | partial | KDE widgetStyle + GNOME gsettings; other DEs not covered |
| theme | partial | GTK 4/3/2 chain + gsettings fallback; upstream "[GTK2/3/4]" combined format not reproduced |
| icons | partial | GTK chain + gsettings |
| font | partial | GTK chain + gsettings |
| cursor | supported | GTK -> env -> icons index.theme -> Xresources chain |
| terminal | partial | process walk + TERM_PROGRAM/TERM fallback; JSON matches upstream shape |
| terminalfont | partial | kitty, alacritty, foot, konsole, gnome-terminal; wezterm Lua configs are never executed (by design) |
| cpu | supported | model cleanup, logical cores, hwmon temperature, x86-64 level, NUMA nodes; JSON matches |
| gpu | partial | sysfs DRM cards + pci.ids/amdgpu.ids; no NVML/Vulkan; multi-GPU supported |
| memory | supported | MemAvailable fallback, ZFS ARC (size-c_min); JSON total/used |
| swap | supported | "Disabled" text; JSON `[]` when absent like upstream |
| disk | supported | upstream isPhysicalDevice filter, hideFolders, subvolume dedupe, volume types, statx birth time |
| localip | partial | default-route interfaces, CIDR; link-local v6 hidden; MAC/MTU/speed options not implemented |
| battery | partial | capacity/status/model; scope Device skipped; JSON `[]` when absent |
| poweradapter | partial | Mains/USB online; JSON `[]` when absent |
| locale | supported | LC_ALL -> LANG -> C (upstream uses setlocale(LC_TIME) as third step; env-only here) |
| break | supported | blank line; unsupported in JSON like upstream |
| colors | supported | 2x8 blocks; hidden when colours off; unsupported in JSON like upstream |

## Format engine
Supported: `{name}`, `{{`/`}}`, `{?name}...{?}`, `{/name}...{/}`.
Missing (upstream has them): substring/index syntax, colour tokens,
number formatting flags, Lua. Unknown placeholders pass through literally
with a warning; COMPATIBILITY tracks each as `missing`.

## CLI
Supported: `-c`, `-s`, `-l`, `--format`, `--gen-config`, `--print-structure`,
`--pipe`, `--stat`, `--help`, `--version`. Missing: upstream's per-module
long options (`--os-format` style), `--logo-color-*`, preset files, pipe
presets.

## Verified environment
Debian GNU/Linux 13 (trixie) container, Linux 5.10.134, x86_64, 2 vCPU,
no desktop session, no battery, no DRM device. Desktop/hardware-specific
behaviour (DE versions, battery strings, DRM paths) is fixture-tested, not
verified on real hardware — see the final report's "not verified" section.
