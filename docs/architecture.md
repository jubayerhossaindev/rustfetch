# Architecture

```
args (cli.rs)
  -> config (config/ = jsonc.rs + schema.rs + mod.rs)
  -> module list (modules/mod.rs registry + DEFAULT_STRUCTURE)
  -> shared Context (context.rs: fixture root, env, colours, cache)
  -> detectors (modules/<name>.rs) -> typed Vec<Entry> (types.rs)
  -> renderer (render/layout.rs text|json) or JSON writer (render/json.rs)
  -> stdout
```

## Invariants
1. **Detectors never print.** They return `Result<Vec<Entry>, ModuleError>`.
2. **Render never touches the filesystem.** All reads happen in detectors
   through `Context::path(rel)` (fixture-root aware) and `src/sys`.
3. **`unsafe` lives only in `src/sys/`.** Every block carries a SAFETY
   comment; the crate root is `#![deny(unsafe_code)]` with a single
   `#[allow(unsafe_code)]` on the sys module.
4. **Bounded everything.** Every untrusted file read goes through
   `util::bounded` (size caps, regular-file check — FIFOs/devices refused).
   Potentially blocking work (statvfs on network FS, `shell --version`,
   `rpm -qa`) runs on worker threads with deadlines (`util::timeout`,
   `util::subprocess`).
5. **Sanitise at the boundary.** Every string that comes from the machine
   passes `util::sanitize` (ANSI/C0/C1 stripped) before it becomes an
   Entry; JSON escaping is separate (render/json.rs).
6. **Panic containment.** The scheduler wraps every detector in
   catch_unwind; panic != crash. `panic = "unwind"` is kept for that.
7. **No re-expansion.** Format-engine output is never fed back into the
   placeholder engine (injection guard).

## Scheduling
`modules::run_modules` starts slow modules (packages, shell, disk) on
worker threads first, runs the fast ones inline in configured order, then
joins slow results with a 4 s deadline. Order of output always follows the
configured structure.

## Module contract
```rust
fn detect(&Context, &ModuleOptions) -> Result<Vec<Entry>, ModuleError>
```
- `Entry.default_text` — the rendered line for text mode.
- `Entry.fields` — machine-readable values (format engine + JSON).
- `Entry.key_args` — render hints (`key`, `keyColor`, `jsonEmpty`).
- `NotAvailable`/empty result = module hidden in text; upstream-compatible
  JSON side effects are defined per module (see render_json quirks).

## Where to change things
- New module: `src/modules/<name>.rs` + registry line in
  `src/modules/mod.rs` (+ COMPATIBILITY.md row). See docs/adding-a-module.md.
- New CLI flag: `src/cli.rs` parse + dispatch in `src/lib.rs` + man page +
  completions (they are static; keep them in sync).
- Detection logic changes: update the oracle diff (`scripts/compare_upstream.sh`)
  and fixtures if the fake filesystem changes.
