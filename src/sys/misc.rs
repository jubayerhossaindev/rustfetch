//! Miscellaneous libc queries (`sysconf`, `localtime_r`). Kept tiny.

/// Page size via sysconf(_SC_PAGESIZE); 4096 as a safe fallback.
pub fn page_size() -> i64 {
    // SAFETY: sysconf(_SC_PAGESIZE) is a pure query; cannot fail meaningfully.
    let rc = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if rc <= 0 { 4096 } else { rc }
}

/// Broken-down local time as produced by localtime_r(3).
pub struct LocalTime {
    pub year: i64, // full year, e.g. 2026
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// Offset from UTC in seconds (tm_gmtoff).
    pub gmtoff: i64,
}

/// Convert a Unix timestamp to local time. `None` when localtime fails.
pub fn local_time(unix_secs: i64) -> Option<LocalTime> {
    let t: libc::time_t = unix_secs as libc::time_t;
    // SAFETY: `tm` is a zero-initialized output struct owned by this thread;
    // localtime_r writes into it and returns a pointer to it on success.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: see above.
    let ptr = unsafe { libc::localtime_r(&t, &mut tm) };
    if ptr.is_null() {
        return None;
    }
    Some(LocalTime {
        year: tm.tm_year as i64 + 1900,
        month: (tm.tm_mon + 1) as u32,
        day: tm.tm_mday as u32,
        hour: tm.tm_hour as u32,
        minute: tm.tm_min as u32,
        second: tm.tm_sec as u32,
        gmtoff: tm.tm_gmtoff as i64,
    })
}

/// Upstream-style timestamp: `2026-12-10T09:50:47.087+0000`.
pub fn format_timestamp(unix_ms: i64) -> String {
    let secs = unix_ms.div_euclid(1000);
    let ms = unix_ms.rem_euclid(1000);
    let Some(t) = local_time(secs) else {
        return String::new();
    };
    let offset = t.gmtoff / 60;
    let sign = if offset < 0 { '-' } else { '+' };
    let (oh, om) = (offset.abs() / 60, offset.abs() % 60);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}{}{:02}{:02}",
        t.year, t.month, t.day, t.hour, t.minute, t.second, ms, sign, oh, om
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_format() {
        // 2026-01-01T00:00:00.000Z is 1767225600 epoch seconds.
        let s = format_timestamp(1767225600000);
        assert!(s.starts_with("2026-01-01T"), "{s}");
        assert!(s.contains(".000"), "{s}");
        assert!(
            s.ends_with("+0000")
                || s.ends_with("-0000")
                || s.ends_with("+0530")
                || s.ends_with("-0500"),
            "{s}"
        );
    }
}
