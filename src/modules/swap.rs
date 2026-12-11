//! `swap`: SwapTotal - SwapFree; "Disabled" when there is no swap.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded_lossy;
use crate::util::size::format_bytes;

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let path = ctx.path("proc/meminfo");
    let text = read_bounded_lossy(&path, 32 * 1024).map_err(|e| ModuleError::from_io(&path, e))?;
    let kv = crate::modules::memory::parse_meminfo(&text);
    let total = kv
        .iter()
        .find(|(k, _)| k == "SwapTotal")
        .map(|(_, v)| *v)
        .unwrap_or(0);
    let free = kv
        .iter()
        .find(|(k, _)| k == "SwapFree")
        .map(|(_, v)| *v)
        .unwrap_or(0);
    if total == 0 {
        // Upstream: text "Swap: Disabled", JSON "result": [].
        return Ok(vec![
            Entry::new("Disabled")
                .key_arg("jsonEmpty", Value::Bool(true))
                .field("total", Value::Int(0))
                .field("used", Value::Int(0)),
        ]);
    }
    let used = total.saturating_sub(free) * 1024;
    Ok(vec![
        Entry::new(format_bytes(used))
            .field("total", Value::Int((total * 1024) as i64))
            .field("used", Value::Int(used as i64)),
    ])
}
