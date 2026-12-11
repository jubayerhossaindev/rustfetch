//! Binary size formatting matching upstream fastfetch (IEC units by
//! default): divide while `>= 1024`, two decimals, trailing zeros kept
//! (`15.23 GiB`), plain integer below 1 KiB.

/// Format a byte count in IEC binary units with two decimals.
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    let mut size = bytes as f64;
    let mut idx = 0usize;
    while size >= 1024.0 && idx + 1 < UNITS.len() {
        size /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.2} {}", UNITS[idx])
    }
}

/// Integer percent, rounded half up; `0` when total is zero.
pub fn percent(part: f64, total: f64) -> i64 {
    if total <= 0.0 {
        0
    } else {
        ((part / total) * 100.0).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_iec_units() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024), "1.00 KiB");
        assert_eq!(format_bytes(15 * 1024 * 1024), "15.00 MiB");
        assert_eq!(format_bytes(4 * 1024 * 1024 * 1024), "4.00 GiB");
    }

    #[test]
    fn percent_rounds() {
        assert_eq!(percent(50.0, 100.0), 50);
        assert_eq!(percent(1.0, 3.0), 33);
        assert_eq!(percent(2.0, 3.0), 67);
        assert_eq!(percent(1.0, 0.0), 0);
    }
}
