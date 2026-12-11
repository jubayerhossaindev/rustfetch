//! `cursor`: upstream detection chain (GTK4/3/2 -> XCURSOR env ->
//! ~/.icons/default -> .Xresources -> /usr/share/icons/default).

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::modules::gtk;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded_lossy;
use crate::util::sanitize::sanitize_line;

const LIMIT: u64 = 64 * 1024;

/// "Inherits = Adwaita" style lookup in an index.theme file.
fn index_theme_inherits(path: &std::path::Path) -> Option<String> {
    let text = read_bounded_lossy(path, LIMIT).ok()?;
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            if k.trim().eq_ignore_ascii_case("Inherits") {
                let v = sanitize_line(v.trim());
                if !v.is_empty() {
                    return Some(v);
                }
            }
        }
    }
    None
}

/// "Xcursor.theme :" style lookup in ~/.Xresources.
fn xresources_theme(path: &std::path::Path) -> Option<String> {
    let text = read_bounded_lossy(path, LIMIT).ok()?;
    for line in text.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("Xcursor.theme") {
                let v = sanitize_line(v.trim());
                if !v.is_empty() {
                    return Some(v);
                }
            }
        }
    }
    None
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    // 1. GTK cursor settings.
    let mut theme = gtk::gtk_setting(ctx, "gtk-cursor-theme-name");
    let mut size = gtk::gtk_setting(ctx, "gtk-cursor-theme-size");
    // 2. Environment.
    if theme.is_none() {
        theme = ctx.env_str("XCURSOR_THEME").filter(|s| !s.is_empty());
        if size.is_none() {
            size = ctx.env_str("XCURSOR_SIZE").filter(|s| !s.is_empty());
        }
    }
    // 3-5. Icon index defaults and X resources.
    if theme.is_none() {
        if let Some(home) = ctx.env_str("HOME") {
            let base = ctx.path(home.trim_start_matches('/'));
            theme = index_theme_inherits(&base.join(".icons/default/index.theme"))
                .or_else(|| xresources_theme(&base.join(".Xresources")));
        }
    }
    if theme.is_none() {
        theme = index_theme_inherits(&ctx.path("usr/share/icons/default/index.theme"));
    }
    let theme =
        theme.ok_or_else(|| ModuleError::NotAvailable("couldn't find cursor".to_string()))?;
    let text = match &size {
        Some(s) if s.parse::<u32>().is_ok() => format!("{theme}, size {s}"),
        _ => theme.clone(),
    };
    Ok(vec![
        Entry::new(text)
            .field("theme", Value::Str(theme))
            .field("size", Value::Str(size.unwrap_or_default())),
    ])
}
