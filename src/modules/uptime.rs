//! `uptime`: /proc/uptime -> upstream duration format; JSON uses
//! milliseconds and a boot timestamp like upstream.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::sys::misc::format_timestamp;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_trimmed;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let path = ctx.path("proc/uptime");
    let text = read_trimmed(&path, 4 * 1024).map_err(|e| ModuleError::from_io(&path, e))?;
    let secs: f64 = text
        .split_whitespace()
        .next()
        .and_then(|t| t.parse().ok())
        .ok_or_else(|| ModuleError::Parse {
            source: "proc/uptime".into(),
            detail: "no number".into(),
        })?;
    Ok(vec![format_entry(secs)])
}

pub fn format_entry(total_seconds: f64) -> Entry {
    // Upstream rounds to the nearest second first ((ms + 500) / 1000).
    let total_ms = (total_seconds * 1000.0).round() as i64;
    let total = ((total_ms + 500) / 1000) as u64;
    let mut total_min = total / 60;
    if total % 60 >= 30 {
        total_min += 1;
    }
    let (days, hours, minutes) = if total < 60 {
        (0, 0, 0)
    } else {
        (
            (total_min / 1440) as u32,
            ((total_min % 1440) / 60) as u32,
            (total_min % 60) as u32,
        )
    };
    let text = format_text(total, days, hours, minutes);

    let boot_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
        .saturating_sub(total_ms);
    Entry::new(text)
        .field("uptime", Value::Int(total_ms))
        .field("bootTime", Value::Str(format_timestamp(boot_ms)))
}

fn format_text(total: u64, days: u32, hours: u32, minutes: u32) -> String {
    if total < 60 {
        return format!("{total} seconds");
    }
    let mut parts: Vec<String> = Vec::new();
    if days > 0 {
        let mut p = if days == 1 {
            "1 day".into()
        } else {
            format!("{days} days")
        };
        if days >= 100 {
            p.push_str("(!)");
        }
        parts.push(p);
    }
    if hours > 0 {
        parts.push(if hours == 1 {
            "1 hour".into()
        } else {
            format!("{hours} hours")
        });
    }
    if minutes > 0 {
        parts.push(if minutes == 1 {
            "1 min".into()
        } else {
            format!("{minutes} mins")
        });
    }
    if parts.is_empty() {
        return "0 mins".to_string();
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_like_upstream() {
        assert_eq!(format_entry(45.0).default_text, "45 seconds");
        assert_eq!(format_entry(59.9).default_text, "1 min");
        assert_eq!(format_entry(90.0).default_text, "2 mins");
        assert_eq!(format_entry(3600.0).default_text, "1 hour");
        assert_eq!(format_entry(3690.0).default_text, "1 hour, 2 mins");
        assert_eq!(
            format_entry(86400.0 + 7200.0 + 180.0).default_text,
            "1 day, 2 hours, 3 mins"
        );
        assert_eq!(format_entry(86400.0 * 100.0).default_text, "100 days(!)");
        assert_eq!(format_entry(86400.0).default_text, "1 day");
    }
}
