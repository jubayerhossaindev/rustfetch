//! Shared GTK/KDE settings readers for theme, icons, font, wmtheme, cursor.

use crate::context::Context;
use crate::util::bounded::read_bounded_lossy;
use crate::util::ini::Ini;
use crate::util::sanitize::sanitize_line;
use std::path::PathBuf;

pub const LIMIT: u64 = 256 * 1024;

pub fn home_path(ctx: &Context, rel: &str) -> Option<PathBuf> {
    let home = ctx.env_str("HOME").filter(|h| !h.is_empty())?;
    Some(ctx.resolve_home(&home).join(rel))
}

fn read_ini(ctx: &Context, rel: &str) -> Option<Ini> {
    let path = home_path(ctx, rel)?;
    let text = read_bounded_lossy(&path, LIMIT).ok()?;
    Some(Ini::parse(&text))
}

/// GTK theme/icon/font setting: gtk-4.0 -> gtk-3.0 -> gtkrc-2.0.
pub fn gtk_setting(ctx: &Context, key: &str) -> Option<String> {
    for rel in [
        ".config/gtk-4.0/settings.ini",
        ".config/gtk-3.0/settings.ini",
    ] {
        if let Some(ini) = read_ini(ctx, rel) {
            if let Some(v) = ini.get("Settings", key) {
                if !v.is_empty() {
                    return Some(sanitize_line(v));
                }
            }
        }
    }
    if let Some(ini) = read_ini(ctx, ".gtkrc-2.0") {
        if let Some(v) = ini.get_any_section(key) {
            if !v.is_empty() {
                return Some(sanitize_line(v));
            }
        }
    }
    None
}

/// KDE kdeglobals value from a section.
pub fn kde_setting(ctx: &Context, section: &str, key: &str) -> Option<String> {
    let ini = read_ini(ctx, ".config/kdeglobals")?;
    ini.get(section, key)
        .map(sanitize_line)
        .filter(|v| !v.is_empty())
}

/// kcminputrc cursor settings.
pub fn cursor_setting(ctx: &Context, key: &str) -> Option<String> {
    let ini = read_ini(ctx, ".config/kcminputrc")?;
    ini.get("Mouse", key)
        .map(sanitize_line)
        .filter(|v| !v.is_empty())
}

/// Last-resort GNOME setting via gsettings (fixed argv, bounded).
/// True when a display session exists (gsettings needs one to answer).
pub fn has_display_session(ctx: &Context) -> bool {
    ctx.env_str("WAYLAND_DISPLAY").is_some()
        || ctx.env_str("DISPLAY").is_some()
        || ctx
            .env_str("XDG_SESSION_TYPE")
            .map(|s| s == "x11" || s == "wayland")
            .unwrap_or(false)
}

pub fn gsettings(schema: &str, key: &str) -> Option<String> {
    let out = crate::util::subprocess::run_captured(
        &["gsettings", "get", schema, key],
        std::time::Duration::from_millis(400),
    )?;
    let v = out.trim().trim_matches(|c| c == '\'' || c == '"');
    if v.is_empty() {
        None
    } else {
        Some(sanitize_line(v))
    }
}
