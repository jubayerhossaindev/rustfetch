//! `battery`: /sys/class/power_supply, type Battery, scope Device skipped.
//! Text: `NN% [Status, Status]` with upstream status strings.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_trimmed;
use crate::util::sanitize::clean_value;

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let dir = ctx.path("sys/class/power_supply");
    let Ok(read) = std::fs::read_dir(&dir) else {
        // Upstream: no power supply data -> empty result (hidden in text).
        return Ok(vec![]);
    };
    let mut entries = Vec::new();
    for supply in read.flatten() {
        let supply_name = supply.file_name().to_string_lossy().into_owned();
        let base = supply.path();
        let type_text = read_trimmed(&base.join("type"), 64).unwrap_or_default();
        if clean_value(&type_text) != "Battery" {
            continue;
        }
        if let Ok(scope) = read_trimmed(&base.join("scope"), 64) {
            if clean_value(&scope) == "Device" {
                continue; // mouse/keyboard batteries
            }
        }
        let Some(capacity) = read_trimmed(&base.join("capacity"), 64)
            .ok()
            .and_then(|t| clean_value(&t).parse::<i64>().ok())
        else {
            continue; // `capacity` must exist (upstream rule)
        };
        let status_raw = read_trimmed(&base.join("status"), 64).unwrap_or_default();
        let status = clean_value(&status_raw);
        let status_text = match status.as_str() {
            "Charging" => "Charging",
            "Discharging" => "Discharging",
            "Not charging" => "Not charging",
            "Full" => "AC Connected",
            "" => "Unknown",
            _ => "Unknown",
        };
        let model = read_trimmed(&base.join("model_name"), 256)
            .ok()
            .map(|t| clean_value(&t))
            .filter(|m| !m.is_empty());
        let mut entry = Entry::new(format!("{capacity}% [{status_text}]"))
            .field("capacity", Value::Int(capacity))
            .field("status", Value::Str(status))
            .field("modelName", Value::Str(model.clone().unwrap_or_default()))
            .key_arg("key", Value::Str(format!("Battery ({supply_name})")));
        if let Some(m) = model {
            entry = entry.with_text(format!("{capacity}% [{status_text}] {m}"));
        }
        entries.push(entry);
    }
    if entries.is_empty() {
        // Upstream: absent batteries are an empty JSON result, hidden in text.
        return Ok(vec![]);
    }
    Ok(entries)
}
