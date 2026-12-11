//! `packages`: dpkg, apk, flatpak, pacman, rpm, snap — upstream output
//! order and the flatpak-system/flatpak-user naming rule.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded_lossy;
use crate::util::sanitize::sanitize_line;
use crate::util::subprocess::run_captured;
use std::time::Duration;

const STATUS_LIMIT: u64 = 8 * 1024 * 1024;

/// dpkg: count packages whose Status ends with "installed".
/// Byte-level: the status database can approach 1 MB and a full lossy
/// String conversion would dominate the module's cost.
pub fn count_dpkg(status_db: &str) -> u64 {
    count_dpkg_bytes(status_db.as_bytes())
}

pub fn count_dpkg_bytes(db: &[u8]) -> u64 {
    let mut count = 0u64;
    let mut in_package = false;
    for line in db.split(|&b| b == b'\n') {
        if line.is_empty() {
            in_package = false;
            continue;
        }
        if let Some(rest) = line.strip_prefix(b"Status:".as_slice()) {
            let last = rest
                .rsplit(|&b| b == b' ' || b == b'\t')
                .find(|t| !t.is_empty());
            if in_package && last == Some(b"installed") {
                count += 1;
            }
        } else if line.starts_with(b"Package:".as_slice()) {
            in_package = true;
        }
    }
    count
}

/// apk: count "P:" lines.
pub fn count_apk(db: &str) -> u64 {
    db.lines().filter(|l| l.starts_with("P:")).count() as u64
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let mut parts: Vec<String> = Vec::new();
    let mut fields: Vec<(&'static str, Value)> = Vec::new();

    // apk
    if let Ok(db) = read_bounded_lossy(&ctx.path("lib/apk/db/installed"), 8 * 1024 * 1024) {
        let n = count_apk(&db);
        if n > 0 {
            fields.push(("apk", Value::Int(n as i64)));
            parts.push(format!("{n} (apk)"));
        }
    }

    // dpkg
    if let Ok(db) =
        crate::util::bounded::read_bounded(&ctx.path("var/lib/dpkg/status"), STATUS_LIMIT)
    {
        let n = count_dpkg_bytes(&db);
        if n > 0 {
            fields.push(("dpkg", Value::Int(n as i64)));
            parts.push(format!("{n} (dpkg)"));
        }
    }

    // flatpak: system + user installs
    let mut flatpak_system = 0u64;
    let mut flatpak_user = 0u64;
    if let Ok(entries) = std::fs::read_dir(ctx.path("var/lib/flatpak/app")) {
        flatpak_system = entries.flatten().count() as u64;
    }
    if let Some(home) = ctx.env_str("HOME").filter(|h| !h.is_empty()) {
        let user_dir = ctx.resolve_home(&home);
        if let Ok(entries) = std::fs::read_dir(user_dir.join(".local/share/flatpak/app")) {
            flatpak_user = entries.flatten().count() as u64;
        }
    }
    if flatpak_system > 0 || flatpak_user > 0 {
        if flatpak_user > 0 {
            fields.push(("flatpakSystem", Value::Int(flatpak_system as i64)));
            fields.push(("flatpakUser", Value::Int(flatpak_user as i64)));
            parts.push(format!("{flatpak_system} (flatpak-system)"));
            parts.push(format!("{flatpak_user} (flatpak-user)"));
        } else {
            fields.push(("flatpakSystem", Value::Int(flatpak_system as i64)));
            parts.push(format!("{flatpak_system} (flatpak)"));
        }
    }

    // pacman: directories under local/
    if let Ok(entries) = std::fs::read_dir(ctx.path("var/lib/pacman/local")) {
        let n = entries.flatten().filter(|e| e.path().is_dir()).count() as u64;
        if n > 0 {
            fields.push(("pacman", Value::Int(n as i64)));
            parts.push(format!("{n} (pacman)"));
        }
    }

    // rpm: fixed argv subprocess, never a shell; gpg-pubkey entries excluded.
    // Skip the spawn entirely when rpm is not installed (saves ~2 ms).
    let rpm_present = std::fs::metadata("/usr/bin/rpm")
        .map(|m| m.is_file())
        .unwrap_or(false)
        || std::fs::metadata("/bin/rpm")
            .map(|m| m.is_file())
            .unwrap_or(false);
    if rpm_present
        && ctx.root == std::path::Path::new("/")
        && let Some(out) = run_captured(&["rpm", "-qa"], Duration::from_secs(2))
    {
        let n = out
            .lines()
            .filter(|l| !l.starts_with("gpg-pubkey") && !l.trim().is_empty())
            .count() as u64;
        if n > 0 {
            fields.push(("rpm", Value::Int(n as i64)));
            parts.push(format!("{n} (rpm)"));
        }
    }

    // snap: package directories under /snap (bin/readme excluded).
    if let Ok(entries) = std::fs::read_dir(ctx.path("snap")) {
        let n = entries
            .flatten()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().to_lowercase();
                e.path().is_dir() && name != "bin" && name != "readme"
            })
            .count() as u64;
        if n > 0 {
            fields.push(("snap", Value::Int(n as i64)));
            parts.push(format!("{n} (snap)"));
        }
    }

    if parts.is_empty() {
        return Err(ModuleError::NotAvailable(
            "no package manager database found".to_string(),
        ));
    }
    let all: i64 = fields
        .iter()
        .filter_map(|(_, v)| match v {
            Value::Int(n) => Some(*n),
            _ => None,
        })
        .sum();
    let mut all_fields = vec![("all", Value::Int(all))];
    all_fields.extend(fields);
    let text = parts
        .iter()
        .map(|p| sanitize_line(p))
        .collect::<Vec<_>>()
        .join(", ");
    Ok(vec![Entry::new(text).with_fields(all_fields)])
}
