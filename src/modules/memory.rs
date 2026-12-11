//! `memory`: MemTotal - MemAvailable (with upstream fallback), ZFS ARC
//! (size - c_min) subtracted like upstream; "Disabled" when total is 0.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded_lossy;
use crate::util::size::{format_bytes, percent};

const LIMIT: u64 = 32 * 1024;

/// Parse /proc/meminfo into kB values for the keys we use.
pub fn parse_meminfo(text: &str) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some((key, rest)) = line.split_once(':') {
            let num: u64 = rest
                .split_whitespace()
                .next()
                .and_then(|t| t.parse().ok())
                .unwrap_or(0);
            out.push((key.trim().to_string(), num));
        }
    }
    out
}

fn get(kv: &[(String, u64)], key: &str) -> Option<u64> {
    kv.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
}

/// kB values -> (used_kb, total_kb) with the upstream fallback rules.
pub fn used_total(kv: &[(String, u64)]) -> Option<(u64, u64)> {
    let total = get(kv, "MemTotal")?;
    let mut available = get(kv, "MemAvailable").unwrap_or(0);
    if available == 0 || available >= total {
        let free = get(kv, "MemFree").unwrap_or(0);
        let buffers = get(kv, "Buffers").unwrap_or(0);
        let cached = get(kv, "Cached").unwrap_or(0);
        let sreclaim = get(kv, "SReclaimable").unwrap_or(0);
        let shmem = get(kv, "Shmem").unwrap_or(0);
        available = free + buffers + cached + sreclaim - shmem;
    }
    Some((total.saturating_sub(available), total))
}

/// ZFS ARC (size - c_min, bytes) if present, else 0.
pub fn arc_bytes(text: &str) -> u64 {
    let mut size = 0u64;
    let mut cmin = 0u64;
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let Some(name) = it.next() else { continue };
        let value: u64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        match name {
            "size" => size = value,
            "c_min" => cmin = value,
            _ => {}
        }
    }
    size.saturating_sub(cmin)
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let path = ctx.path("proc/meminfo");
    let text = read_bounded_lossy(&path, LIMIT).map_err(|e| ModuleError::from_io(&path, e))?;
    let kv = parse_meminfo(&text);
    let Some((used_kb, total_kb)) = used_total(&kv) else {
        return Err(ModuleError::Parse {
            source: "proc/meminfo".into(),
            detail: "MemTotal missing".into(),
        });
    };
    let mut used_bytes = used_kb * 1024;
    if used_bytes > 0 {
        if let Ok(arc) = read_bounded_lossy(&ctx.path("proc/spl/kstat/zfs/arcstats"), LIMIT) {
            let arc = arc_bytes(&arc);
            used_bytes = used_bytes.saturating_sub(arc);
        }
    }
    let total_bytes = total_kb * 1024;
    if total_bytes == 0 {
        return Ok(vec![Entry::new("Disabled")]);
    }
    let text = format!(
        "{} / {} ({}%)",
        format_bytes(used_bytes),
        format_bytes(total_bytes),
        percent(used_bytes as f64, total_bytes as f64)
    );
    Ok(vec![
        Entry::new(text)
            .field("total", Value::Int(total_bytes as i64))
            .field("used", Value::Int(used_bytes as i64)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meminfo_fallback_and_arc() {
        let kv = parse_meminfo(
            "MemTotal:       16000 kB\nMemFree:         2000 kB\nMemAvailable:    8000 kB\nBuffers:          100 kB\nCached:           500 kB\n",
        );
        assert_eq!(used_total(&kv), Some((8000, 16000)));
        let kv2 = parse_meminfo(
            "MemTotal: 100 kB\nMemFree: 10 kB\nBuffers: 5 kB\nCached: 5 kB\nSReclaimable: 1 kB\nShmem: 1 kB",
        );
        assert_eq!(used_total(&kv2), Some((80, 100)));
        assert_eq!(
            arc_bytes("hdr line\nsize 2097152\nc_min 1048576\n"),
            1048576
        );
    }
}
