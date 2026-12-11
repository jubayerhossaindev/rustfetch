//! `gpu`: PCI display controllers from /sys/class/drm/card*/device,
//! named via pci.ids and amdgpu.ids when available.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_trimmed;
use crate::util::sanitize::clean_value;

/// Look up `vendor:device` names from a pci.ids database text.
pub fn pci_ids_lookup(db: &str, vendor: &str, device: &str) -> Option<String> {
    let mut in_vendor = false;
    for line in db.lines() {
        if line.starts_with('\t') || line.starts_with("  ") {
            if !in_vendor {
                continue;
            }
            // Device line: one tab (or spaces), "id  name".
            let rest = line.trim_start_matches(['\t', ' ']);
            if rest.starts_with('\t') {
                continue; // subsystem line
            }
            let mut it = rest.splitn(2, ' ');
            let id = it.next().unwrap_or("");
            let name = it.next().unwrap_or("").trim();
            if id == device && !name.is_empty() {
                return Some(name.to_string());
            }
        } else {
            in_vendor = line.starts_with(vendor);
        }
    }
    None
}

/// amdgpu.ids format: `vendor,device,name`.
pub fn amdgpu_ids_lookup(db: &str, vendor: &str, device: &str) -> Option<String> {
    for line in db.lines() {
        let mut it = line.splitn(3, ',');
        let v = it.next()?.trim();
        let d = it.next()?.trim();
        let n = it.next()?.trim();
        if v == vendor && d == device && !n.is_empty() {
            return Some(n.to_string());
        }
    }
    None
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let mut entries = Vec::new();
    let dir = ctx.path("sys/class/drm");
    let Ok(read) = std::fs::read_dir(&dir) else {
        return Err(ModuleError::NotAvailable(
            "no DRM devices found".to_string(),
        ));
    };
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // Only cardN (not cardN-HDMI-A-1 connectors).
        let core = name.strip_prefix("card").unwrap_or(&name);
        if !core.chars().all(|c| c.is_ascii_digit()) || core.is_empty() {
            continue;
        }
        let dev = entry.path().join("device");
        let vendor = match read_trimmed(&dev.join("vendor"), 64) {
            Ok(v) => clean_value(&v),
            Err(_) => continue, // connector-only card or no PCI device
        };
        let device = match read_trimmed(&dev.join("device"), 64) {
            Ok(v) => clean_value(&v),
            Err(_) => continue,
        };
        // Class check: 0x03xxxx = display controller.
        let class = read_trimmed(&dev.join("class"), 64)
            .map(|c| clean_value(&c))
            .unwrap_or_default();
        if !class.is_empty() && !class.starts_with("0x03") {
            continue;
        }
        let vendor_id = vendor.trim_start_matches("0x").to_lowercase();
        let device_id = device.trim_start_matches("0x").to_lowercase();

        let mut gpu_name: Option<String> = None;
        for rel in [
            "usr/share/libdrm/amdgpu.ids",
            "usr/share/hwdata/pci.ids",
            "usr/share/misc/pci.ids",
        ] {
            if let Ok(db) =
                crate::util::bounded::read_bounded_lossy(&ctx.path(rel), 4 * 1024 * 1024)
            {
                gpu_name = if rel.ends_with("amdgpu.ids") {
                    amdgpu_ids_lookup(&db, &vendor_id, &device_id)
                } else {
                    pci_ids_lookup(&db, &vendor_id, &device_id)
                };
                if gpu_name.is_some() {
                    break;
                }
            }
        }
        let text = gpu_name.unwrap_or_else(|| format!("{vendor_id}:{device_id}"));
        entries.push(
            Entry::new(text.clone())
                .field("vendor", Value::Str(vendor_id))
                .field("device", Value::Str(device_id))
                .field("name", Value::Str(text)),
        );
    }
    if entries.is_empty() {
        return Err(ModuleError::NotAvailable(
            "no PCI display controller found".to_string(),
        ));
    }
    Ok(entries)
}
