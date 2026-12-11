//! `display`: sysfs DRM connectors (status/modes/edid).
//!
//! Deviation (documented in DECISIONS.md + COMPATIBILITY.md): upstream
//! uses DRM ioctls (MODE_GETRESOURCES etc.) for resolution/refresh and
//! EDID for monitor identity. rustfetch v1 reads the sysfs mirror instead:
//! it needs no /dev/dri access, works in containers, and is fully
//! fixture-testable. DRM ioctl path is on the roadmap.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded;
use crate::util::sanitize::clean_value;

const EDID_LIMIT: u64 = 32 * 1024;

/// Extract the monitor name from a raw EDID buffer (descriptor tag 0xFC).
pub fn edid_name(edid: &[u8]) -> Option<String> {
    if edid.len() < 128 || edid[..8] != [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00] {
        return None;
    }
    for off in [54usize, 72, 90, 108] {
        if off + 18 > edid.len() {
            continue;
        }
        if edid[off + 3] == 0xFC {
            let raw = &edid[off + 5..off + 18];
            let text: String = raw
                .iter()
                .take_while(|&&b| (0x20..0x7f).contains(&b))
                .map(|&b| b as char)
                .collect();
            let text = text.trim().to_string();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

/// (h_size_cm, v_size_cm) from EDID bytes 21/22.
pub fn edid_size(edid: &[u8]) -> Option<(u32, u32)> {
    if edid.len() < 23 {
        return None;
    }
    let (h, v) = (edid[21] as u32, edid[22] as u32);
    if h == 0 && v == 0 { None } else { Some((h, v)) }
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let dir = ctx.path("sys/class/drm");
    let Ok(read) = std::fs::read_dir(&dir) else {
        return Err(ModuleError::NotAvailable(
            "no DRM connectors found".to_string(),
        ));
    };
    let mut entries = Vec::new();
    for connector in read.flatten() {
        let name = connector.file_name().to_string_lossy().into_owned();
        if !name.contains('-') {
            continue; // cardN core, not a connector
        }
        let base = connector.path();
        let status = read_bounded(&base.join("status"), 64)
            .map(|b| String::from_utf8_lossy(&b).trim().to_string())
            .unwrap_or_default();
        if status != "connected" {
            continue;
        }
        let modes = read_bounded(&base.join("modes"), 8 * 1024)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let resolution = modes
            .lines()
            .map(clean_value)
            .find(|l| !l.is_empty())
            .unwrap_or_default();
        let edid = read_bounded(&base.join("edid"), EDID_LIMIT).unwrap_or_default();
        let monitor = edid_name(&edid).unwrap_or_default();
        let size = edid_size(&edid);

        let mut text = resolution.clone();
        if !monitor.is_empty() {
            text = format!("{monitor}: {text}");
        }
        if let Some((h, v)) = size {
            text.push_str(&format!(" ({h}x{v} cm)"));
        }
        if text.is_empty() {
            continue;
        }
        let connector_label = name
            .split_once('-')
            .map(|(_, rest)| rest.to_string())
            .unwrap_or_else(|| name.clone());
        entries.push(
            Entry::new(text)
                .field("connector", Value::Str(connector_label.clone()))
                .field("monitor", Value::Str(monitor))
                .field("resolution", Value::Str(resolution))
                .key_arg("key", Value::Str(format!("Display ({connector_label})"))),
        );
    }
    if entries.is_empty() {
        return Err(ModuleError::NotAvailable(
            "no connected display found".to_string(),
        ));
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_edid() -> Vec<u8> {
        let mut edid = vec![0x00u8; 128];
        edid[..8].copy_from_slice(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]);
        edid[21] = 61;
        edid[22] = 34;
        // Name descriptor at offset 108, tag 0xFC.
        edid[108 + 3] = 0xFC;
        let label = b"DELL U2723QE";
        edid[108 + 5..108 + 5 + label.len()].copy_from_slice(label);
        edid
    }

    #[test]
    fn edid_parsing() {
        let edid = sample_edid();
        assert_eq!(edid_name(&edid).as_deref(), Some("DELL U2723QE"));
        assert_eq!(edid_size(&edid), Some((61, 34)));
        assert_eq!(edid_name(&[0u8; 20]), None);
    }
}
