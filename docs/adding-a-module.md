# Adding a module

A module is one file plus one registry line.

1. Create `src/modules/<name>.rs`:

```rust
//! `<name>`: one line about the data source.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_trimmed;
use crate::util::sanitize::sanitize_line;

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let path = ctx.path("sys/class/<something>/value");
    let raw = read_trimmed(&path, 1024).map_err(|e| ModuleError::from_io(&path, e))?;
    let value = sanitize_line(&raw);
    Ok(vec![Entry::new(value.clone())
        .field("value", Value::Str(value))])
}
```

2. Register it in `src/modules/mod.rs`:

```rust
pub mod <name>;                    // alphabetical, with the other mods
def!("<name>", "<JsonType>", "<Default Key>", false, false, <name>),
//           json type        key            slow? json_list?
```

and add it to `DEFAULT_STRUCTURE` only if it belongs in the default
output (upstream defaultOrder decides the position).

3. Behaviour rules:
- Read through `ctx.path(...)` so fixtures work; never an absolute path.
- Bound every read (`read_trimmed`/`read_bounded_lossy`) and sanitise every
  string that will be printed (`sanitize_line`).
- `Err(ModuleError::NotAvailable(...))` hides the module in text mode.
  Return `Ok(vec![])` instead when upstream emits an empty JSON list.
- JSON output is built from `fields`; match upstream field names exactly
  (compare with `scripts/compare_upstream.sh`).

4. Tests:
- Add fixture data under `tests/fixtures/<scenario>/...` (keep values
  synthetic: no real serials, MACs, IPs, hostnames).
- Add a case in `tests/modules.rs` asserting the text and one JSON field.
- Run `./scripts/quality_gate.sh`.

5. Documentation: add a row to COMPATIBILITY.md and mention the module in
README.md and the man page + completions.
