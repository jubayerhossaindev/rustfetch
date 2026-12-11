# Configuration guide

Config file: `$XDG_CONFIG_HOME/rustfetch/config.jsonc`, falling back to
`~/.config/rustfetch/config.jsonc`. Generate a commented example with
`rustfetch --gen-config` (it never overwrites). The format is JSONC: `//` and
`/* */` comments, trailing commas, and a BOM are all accepted. Invalid
input fails fast with the key path plus line and column:

```
error: unknown config key 'loggo' (at $.loggo) (line 3, column 5) in ~/.config/rustfetch/config.jsonc
```

Nothing is silently ignored: unknown keys, unknown modules, wrong types and
invalid colours are hard errors. Duplicate keys warn and the last value wins.

## Top-level keys

```jsonc
{
    "logo": {
        "type": "auto",            // auto | builtin | file | none
        "source": "arch",          // builtin name (for "builtin") or path (for "file")
        "color": { "1": "cyan", "2": "bright_cyan" }   // logo slots $1..$9
    },
    "display": {
        "separator": ": ",
        "color": { "keys": "blue", "title": "green" }
    },
    "modules": [
        "title", "separator", "os", "kernel",
        { "type": "cpu", "key": "Processor", "keyColor": "red", "format": "{name} ({coresOnline})" },
        "break", "colors"
    ]
}
```

- `logo.type`: `auto` detects the distro from os-release (ID, then
  ID_LIKE, then generic); `builtin` uses `source` as a name; `file` loads
  a text logo from `source` (128 KiB cap, escape sequences stripped,
  `$1..$9` colour slots, `$$` literal `$`); `none` disables the logo.
- Built-in logo artwork includes popular Linux distributions plus Android,
  Windows, macOS, BSD variants, and ChromeOS. Select OS-family logos manually
  with `--logo`; this artwork does not add non-Linux system detection.
- The repository vendors 534 Fastfetch ASCII artwork files under
  `src/logo/ascii/`, preserving the upstream letter-directory layout.
  The current builtin name/alias resolver exposes a smaller, explicit subset;
  the full collection is preserved for packaging and future catalogue work.
  See `NOTICE` and `THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt` for provenance
  and licensing.
- `display.color.keys/title`: named colours (black..white, bright_*), or
  `#RRGGBB`.
- `modules`: a list of module names, or objects with `type`, `key`,
  `keyColor`, `format`. Unknown module names are rejected at load time.

## Format strings

Per-module `format` replaces the default text. Syntax:

| Token | Meaning |
| --- | --- |
| `{name}` | value of field `name` (absent -> nothing, unknown -> literal + warning) |
| `{{`, `}}` | literal `{`, `}` |
| `{?name}...{?}` | emit inner text only when `name` is present |
| `{/name}...{/}` | emit inner text only when `name` is absent |

Available field names per module are the JSON result keys (see
`rustfetch --format json -s <module>`). Example:

```jsonc
{ "type": "memory", "format": "{used} of {total} {?percentage}({percentage}%){?}" }
```

Note: upstream features rustfetch does not support (substring/index syntax,
colour tokens, Lua) are documented as `missing` in COMPATIBILITY.md; using
an unknown placeholder prints a warning instead of failing the run.

## CLI overrides

CLI beats config beats defaults for logo and modules:
`rustfetch -c none -s "os:cpu" -l none --pipe false`. `--pipe true` forces plain
output even on a tty; `--pipe false` forces colours even in a pipe.
`NO_COLOR` is honoured unless overridden by `--pipe false`.
