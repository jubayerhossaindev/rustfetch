//! `de`: XDG_CURRENT_DESKTOP -> XDG_SESSION_DESKTOP -> DESKTOP_SESSION;
//! GNOME version from /usr/share/gnome/gnome-version.xml.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded_lossy;
use crate::util::sanitize::sanitize_line;

fn gnome_version(ctx: &Context) -> Option<String> {
    let text =
        read_bounded_lossy(&ctx.path("usr/share/gnome/gnome-version.xml"), 64 * 1024).ok()?;
    let tag = |name: &str| {
        let open = format!("<{name}>");
        let close = format!("</{name}>");
        let start = text.find(&open)? + open.len();
        let end = text[start..].find(&close)? + start;
        Some(text[start..end].to_string())
    };
    let platform = tag("platform")?;
    let minor = tag("minor").unwrap_or_default();
    let micro = tag("micro").unwrap_or_default();
    let mut v = platform;
    if !minor.is_empty() {
        v.push('.');
        v.push_str(&minor);
        if !micro.is_empty() {
            v.push('.');
            v.push_str(&micro);
        }
    }
    Some(v)
}

/// First meaningful desktop name from `ubuntu:GNOME` style values.
pub fn pick_desktop(env_value: &str) -> Option<String> {
    env_value
        .split(':')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .find(|s| !matches!(*s, "ubuntu" | "debian" | "pop" | "nixos" | "arch"))
        .map(|s| {
            // "GNOME-Flashback" style stays; normalise casing of known names.
            match s.to_lowercase().as_str() {
                "gnome" => "GNOME".to_string(),
                "kde" => "KDE".to_string(),
                "xfce" => "Xfce".to_string(),
                "mate" => "MATE".to_string(),
                "cinnamon" => "Cinnamon".to_string(),
                "lxqt" => "LXQt".to_string(),
                "lxde" => "LXDE".to_string(),
                "budgie" => "Budgie".to_string(),
                "deepin" => "Deepin".to_string(),
                "unity" => "Unity".to_string(),
                _ => s.to_string(),
            }
        })
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let name = ctx
        .env_str("XDG_CURRENT_DESKTOP")
        .and_then(|v| pick_desktop(&v))
        .or_else(|| {
            ctx.env_str("XDG_SESSION_DESKTOP")
                .filter(|s| !s.is_empty())
                .map(|s| sanitize_line(&s))
        })
        .or_else(|| {
            ctx.env_str("DESKTOP_SESSION")
                .filter(|s| !s.is_empty())
                .map(|s| sanitize_line(&s))
        });
    let name =
        name.ok_or_else(|| ModuleError::NotAvailable("no desktop environment".to_string()))?;

    let version = if name == "GNOME" {
        gnome_version(ctx)
    } else {
        None
    };
    let text = match &version {
        Some(v) => format!("{name} {v}"),
        None => name.clone(),
    };
    let mut entry = Entry::new(text).field("name", Value::Str(name));
    if let Some(v) = version {
        entry = entry.field("version", Value::Str(sanitize_line(&v)));
    }
    Ok(vec![entry])
}
