//! `poweradapter`: Mains/USB supply online state; hidden when absent.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_trimmed;
use crate::util::sanitize::clean_value;

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let dir = ctx.path("sys/class/power_supply");
    let Ok(read) = std::fs::read_dir(&dir) else {
        return Ok(vec![]);
    };
    for supply in read.flatten() {
        let base = supply.path();
        let type_text = read_trimmed(&base.join("type"), 64).unwrap_or_default();
        let kind = clean_value(&type_text);
        if kind != "Mains" && kind != "USB" {
            continue;
        }
        let online = read_trimmed(&base.join("online"), 64)
            .ok()
            .and_then(|t| clean_value(&t).parse::<i64>().ok())
            .unwrap_or(0);
        let text = if online == 1 {
            "Connected"
        } else {
            "Not connected"
        }
        .to_string();
        return Ok(vec![
            Entry::new(text)
                .field("online", Value::Bool(online == 1))
                .field("type", Value::Str(kind)),
        ]);
    }
    // Upstream: no adapter -> empty JSON result, hidden in text.
    Ok(vec![])
}
