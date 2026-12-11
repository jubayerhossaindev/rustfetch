//! `cpu`: /proc/cpuinfo + sysfs topology + cpufreq; JSON matches upstream:
//! cpu/vendor/packages/cores{physical,logical,online}/frequency{base,max}/
//! coreTypes/temperature/march/numaNodes/codeName/technology.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded_lossy;
use crate::util::sanitize::sanitize_line;

pub struct CpuData {
    pub name: Option<String>,
    pub vendor: String,
    pub packages: u32,
    pub physical: u32,
    pub logical: u32,
    pub base_mhz: i64,
    pub max_mhz: i64,
    pub march: Option<String>,
    pub numa_nodes: u32,
    pub temperature: Option<f64>,
}

/// x86-64 microarchitecture level from CPUID flags (v1..v4).
pub fn x86_64_level(flags: &str) -> Option<&'static str> {
    let has = |f: &str| flags.split_whitespace().any(|x| x == f);
    if has("avx512f") && has("avx512bw") && has("avx512cd") && has("avx512dq") && has("avx512vl") {
        return Some("x86_64-v4");
    }
    if has("avx") && has("avx2") && has("bmi1") && has("bmi2") && has("fma") && has("movbe") {
        return Some("x86_64-v3");
    }
    if has("sse3") && has("ssse3") && has("sse4_1") && has("sse4_2") && has("popcnt") {
        return Some("x86_64-v2");
    }
    if has("sse2") {
        return Some("x86_64-v1");
    }
    None
}

/// CPU temperature from /sys/class/hwmon (coretemp/k10temp/cpu sensors).
pub fn detect_temperature(ctx: &Context) -> Option<f64> {
    let dir = ctx.path("sys/class/hwmon");
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let name = read_bounded_lossy(&entry.path().join("name"), 128).unwrap_or_default();
        let name = name.trim().to_lowercase();
        let is_cpu =
            name.contains("cpu") || name == "coretemp" || name == "k10temp" || name == "zenpower";
        if !is_cpu {
            continue;
        }
        if let Ok(t) = read_bounded_lossy(&entry.path().join("temp1_input"), 128) {
            if let Ok(milli) = t.trim().parse::<f64>() {
                return Some((milli / 1000.0 * 100.0).round() / 100.0);
            }
        }
    }
    None
}

pub fn detect_data(ctx: &Context) -> CpuData {
    let mut name = None;
    let mut vendor = String::new();
    let mut base_mhz = 0i64;
    let mut flags = String::new();
    if let Ok(text) = read_bounded_lossy(&ctx.path("proc/cpuinfo"), 512 * 1024) {
        for line in text.lines() {
            if let Some((k, v)) = line.split_once(':') {
                let (k, v) = (k.trim(), v.trim());
                match k {
                    "model name" | "Model Name" | "Processor" | "Model" | "Hardware" => {
                        let v = sanitize_line(v);
                        if !v.is_empty() {
                            name = Some(v);
                        }
                    }
                    "vendor_id" | "CPU implementer" => vendor = sanitize_line(v),
                    "cpu MHz" => {
                        if base_mhz == 0 {
                            base_mhz = v.parse::<f64>().map(|f| f.round() as i64).unwrap_or(0);
                        }
                    }
                    "flags" | "Features" => flags.push_str(v),
                    _ => {}
                }
            }
        }
    }

    let mut logical = 0u32;
    let mut packages = std::collections::HashSet::new();
    let mut physical = std::collections::HashSet::new();
    let mut max_freq_khz = 0u64;
    if let Ok(entries) = std::fs::read_dir(ctx.path("sys/devices/system/cpu")) {
        for entry in entries.flatten() {
            let n = entry.file_name().to_string_lossy().into_owned();
            if !(n.starts_with("cpu") && n[3..].chars().all(|c| c.is_ascii_digit())) {
                continue;
            }
            logical += 1;
            let topo = entry.path().join("topology");
            let pkg = crate::util::bounded::read_trimmed(&topo.join("physical_package_id"), 64)
                .ok()
                .and_then(|t| u32::from_str_radix(t.trim().trim_start_matches("0x"), 16).ok());
            let core = crate::util::bounded::read_trimmed(&topo.join("core_id"), 64)
                .ok()
                .and_then(|t| u32::from_str_radix(t.trim().trim_start_matches("0x"), 16).ok());
            if let Some(pkg) = pkg {
                packages.insert(pkg);
                if let Some(core) = core {
                    physical.insert((pkg, core));
                }
            }
            let freq = entry.path().join("cpufreq").join("cpuinfo_max_freq");
            if let Ok(t) = read_bounded_lossy(&freq, 1024) {
                if let Ok(khz) = t.trim().parse::<u64>() {
                    max_freq_khz = max_freq_khz.max(khz);
                }
            }
        }
    }

    let numa_nodes = std::fs::read_dir(ctx.path("sys/devices/system/node"))
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| {
                    let n = e.file_name().to_string_lossy().into_owned();
                    n.starts_with("node") && n[4..].chars().all(|c| c.is_ascii_digit())
                })
                .count() as u32
        })
        .unwrap_or(0);

    let march = if flags.is_empty() {
        None
    } else {
        x86_64_level(&flags).map(String::from)
    };
    let temperature = detect_temperature(ctx);

    CpuData {
        name,
        vendor,
        packages: packages.len().max(if logical > 0 { 1 } else { 0 }) as u32,
        physical: physical.len().max(logical as usize) as u32,
        logical: logical.max(1),
        base_mhz,
        max_mhz: (max_freq_khz / 1000) as i64,
        march,
        numa_nodes,
        temperature,
    }
}

/// Upstream frequency format: GHz with two decimals, e.g. `3.20 GHz`.
pub fn format_freq(mhz: i64) -> String {
    if mhz == 0 {
        return String::new();
    }
    format!("{:.2} GHz", mhz as f64 / 1000.0)
}

/// Upstream name cleanup: remove marketing suffixes, Radeon tail, '@'.
pub fn clean_name(raw: &str) -> String {
    const REMOVE: [&str; 17] = [
        " CPU",
        " FPU",
        " APU",
        " Processor",
        " Dual-Core",
        " Quad-Core",
        " Six-Core",
        " Eight-Core",
        " Ten-Core",
        " 2-Core",
        " 4-Core",
        " 6-Core",
        " 8-Core",
        " 10-Core",
        " 12-Core",
        " 14-Core",
        " 16-Core",
    ];
    let mut name = raw.to_string();
    for token in REMOVE {
        while let Some(idx) = name.to_lowercase().find(&token.to_lowercase()) {
            let byte_idx = name[(idx)..].len();
            let _ = byte_idx;
            name.replace_range(idx..idx + token.len(), "");
        }
    }
    for marker in [" w/ Radeon ", " with Radeon "] {
        if let Some(idx) = name.find(marker) {
            name.truncate(idx);
        }
    }
    if let Some(idx) = name.find('@') {
        name.truncate(idx);
    }
    // Collapse duplicate whitespace.
    let mut out = String::with_capacity(name.len());
    let mut last_space = false;
    for c in name.trim().chars() {
        let is_space = c == ' ';
        if !(is_space && last_space) {
            out.push(c);
        }
        last_space = is_space;
    }
    out
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let data = detect_data(ctx);
    if data.name.is_none() && data.vendor.is_empty() && data.logical <= 1 {
        return Err(ModuleError::NotAvailable("no CPU detected".to_string()));
    }
    let cleaned = data.name.as_deref().map(clean_name).unwrap_or_default();
    let mut text = cleaned.clone();
    if text.is_empty() {
        text = if data.vendor.is_empty() {
            "Unknown".to_string()
        } else {
            format!("{} CPU", data.vendor)
        };
    }
    if data.logical > 1 {
        text.push_str(&format!(" ({})", data.logical));
    }
    let freq = if data.max_mhz > 0 {
        format_freq(data.max_mhz)
    } else {
        format_freq(data.base_mhz)
    };
    if !freq.is_empty() {
        text.push_str(" @ ");
        text.push_str(&freq);
    }

    Ok(vec![
        Entry::new(text)
            .field("cpu", Value::Str(cleaned))
            .field("vendor", Value::Str(data.vendor.clone()))
            .field("packages", Value::Int(data.packages as i64))
            .field(
                "cores",
                Value::Obj(vec![
                    ("physical", Value::Int(data.physical as i64)),
                    ("logical", Value::Int(data.logical as i64)),
                    ("online", Value::Int(data.logical as i64)),
                ]),
            )
            .field(
                "frequency",
                Value::Obj(vec![
                    ("base", Value::Int(data.base_mhz)),
                    ("max", Value::Int(data.max_mhz)),
                ]),
            )
            .field("coreTypes", Value::List(Vec::new()))
            .field(
                "temperature",
                data.temperature.map(Value::Float).unwrap_or(Value::Null),
            )
            .field("march", data.march.map(Value::Str).unwrap_or(Value::Null))
            .field("numaNodes", Value::Int(data.numa_nodes as i64))
            .field("codeName", Value::Null)
            .field("technology", Value::Null),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freq_format() {
        assert_eq!(format_freq(3200), "3.20 GHz");
        assert_eq!(format_freq(2437), "2.44 GHz");
        assert_eq!(format_freq(0), "");
    }

    #[test]
    fn march_levels() {
        let f = "sse2 ssse3 sse4_1 sse4_2 popcnt avx avx2 bmi1 bmi2 fma movbe";
        assert_eq!(x86_64_level(f), Some("x86_64-v3"));
        assert_eq!(x86_64_level("sse2"), Some("x86_64-v1"));
        assert_eq!(x86_64_level(""), None);
    }

    #[test]
    fn name_cleanup_matches_upstream() {
        assert_eq!(clean_name("Intel(R) Xeon(R) Processor"), "Intel(R) Xeon(R)");
        assert_eq!(
            clean_name("AMD Ryzen 7 7840HS w/ Radeon 780M Graphics"),
            "AMD Ryzen 7 7840HS"
        );
        assert_eq!(
            clean_name("Intel(R) Core(TM) i5-8250U CPU @ 1.80GHz"),
            "Intel(R) Core(TM) i5-8250U"
        );
        assert_eq!(clean_name("  Dual   Core  "), "Dual Core");
    }
}
