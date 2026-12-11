//! `host`: DMI vendor/name/version, ARM device-tree model, WSL marker.
//! Junk strings (OEM placeholders) are filtered like upstream.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_trimmed;
use crate::util::sanitize::clean_value;

const JUNK: &[&str] = &[
    "",
    "to be filled by o.e.m.",
    "default string",
    "system product name",
    "system version",
    "system manufacturer",
    "no enclosure",
    "not specified",
    "not applicable",
    "none",
    "chassis version",
    "oem",
];

fn is_junk(s: &str) -> bool {
    JUNK.contains(&s.to_lowercase().as_str())
}

fn read(ctx: &Context, rel: &str) -> Option<String> {
    let path = ctx.path(rel);
    read_trimmed(&path, 1024).ok().map(|t| clean_value(&t))
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    // WSL first: the real host cannot be detected from inside.
    if ctx.env_str("WSL_DISTRO_NAME").is_some()
        || ctx.env_str("WSL_DISTRO").is_some()
        || ctx.env_str("WSL_INTEROP").is_some()
    {
        let distro = ctx.env_str("WSL_DISTRO_NAME").unwrap_or_default();
        let text = if distro.is_empty() {
            "Windows (WSL)".to_string()
        } else {
            format!("Windows (WSL {distro})")
        };
        return Ok(vec![
            Entry::new(text)
                .field("family", Value::Str("WSL".to_string()))
                .field("vendor", Value::Str("Microsoft Corporation".to_string())),
        ]);
    }

    let vendor = read(ctx, "sys/class/dmi/id/sys_vendor").unwrap_or_default();
    let name = read(ctx, "sys/class/dmi/id/product_name").unwrap_or_default();
    let version = read(ctx, "sys/class/dmi/id/product_version").unwrap_or_default();

    let mut vendor = if is_junk(&vendor) {
        String::new()
    } else {
        vendor
    };
    let mut name = if is_junk(&name) { String::new() } else { name };
    let version = if is_junk(&version) {
        String::new()
    } else {
        version
    };

    // ARM boards expose the model via device-tree (trailing NUL stripped).
    if vendor.is_empty() && name.is_empty() {
        if let Some(model) = read(ctx, "proc/device-tree/model") {
            if !is_junk(&model) {
                name = model;
            }
        }
        if let Some(v) = read(ctx, "proc/device-tree/manufacturer") {
            if !is_junk(&v) {
                vendor = v;
            }
        }
    }

    let mut parts: Vec<String> = Vec::new();
    if !vendor.is_empty() {
        parts.push(vendor.clone());
    }
    if !name.is_empty() {
        parts.push(name.clone());
    }
    // Version only when it adds information.
    if !version.is_empty() && !name.to_lowercase().contains(&version.to_lowercase()) {
        parts.push(version.clone());
    }
    if parts.is_empty() {
        return Err(ModuleError::NotAvailable(
            "no host identity found".to_string(),
        ));
    }
    let text = parts.join(" ");
    Ok(vec![
        Entry::new(text.clone())
            .field("vendor", Value::Str(vendor))
            .field("name", Value::Str(name))
            .field("version", Value::Str(version)),
    ])
}
