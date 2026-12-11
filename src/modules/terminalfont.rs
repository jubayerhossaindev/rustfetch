//! `terminalfont`: kitty/alacritty/foot/konsole/gnome-terminal config.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded_lossy;
use crate::util::ini::Ini;
use crate::util::sanitize::sanitize_line;

const LIMIT: u64 = 256 * 1024;

fn home_config(ctx: &Context, rel: &str) -> Option<std::path::PathBuf> {
    let home = ctx.env_str("HOME").filter(|h| !h.is_empty())?;
    Some(ctx.resolve_home(&home).join(".config").join(rel))
}

pub fn detect(ctx: &Context, opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    // Which terminal are we in? Reuse the terminal detector's result logic.
    let terminal = crate::modules::terminal::detect(ctx, opts)
        .ok()
        .and_then(|e| {
            e.first()
                .and_then(|e| e.fields.iter().find(|(k, _)| *k == "processName").cloned())
        })
        .and_then(|(_, v)| match v {
            Value::Str(s) => Some(s),
            _ => None,
        });

    let font = match terminal.as_deref() {
        Some("kitty") => home_config(ctx, "kitty/kitty.conf")
            .and_then(|p| read_bounded_lossy(&p, LIMIT).ok())
            .and_then(|t| {
                Ini::parse(&t)
                    .get_any_section("font_family")
                    .map(String::from)
            }),
        Some("alacritty") => home_config(ctx, "alacritty/alacritty.toml")
            .and_then(|p| read_bounded_lossy(&p, LIMIT).ok())
            .and_then(|t| {
                // Nested TOML [font.normal] family = "..."
                let mut current = String::new();
                let mut found = None;
                for line in t.lines() {
                    let line = line.trim();
                    if line.starts_with('[') && line.ends_with(']') {
                        current = line[1..line.len() - 1].to_lowercase();
                    } else if let Some((k, v)) = line.split_once('=') {
                        if (current == "font.normal" || current == "font") && k.trim() == "family" {
                            found = Some(v.trim().trim_matches('"').to_string());
                        }
                    }
                }
                found
            }),
        Some("foot") => home_config(ctx, "foot/foot.ini")
            .and_then(|p| read_bounded_lossy(&p, LIMIT).ok())
            .and_then(|t| Ini::parse(&t).get("main", "font").map(String::from)),
        Some("konsole") => {
            if let Some(home) = ctx.env_str("HOME") {
                let dir = ctx.resolve_home(&home).join(".local/share/konsole");
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        if entry
                            .path()
                            .extension()
                            .map(|e| e == "profile")
                            .unwrap_or(false)
                        {
                            if let Ok(t) = read_bounded_lossy(&entry.path(), LIMIT) {
                                if let Some(f) = t.lines().find_map(|l| {
                                    let (k, v) = l.split_once('=')?;
                                    (k.trim() == "Font").then(|| v.trim().to_string())
                                }) {
                                    return Ok(vec![
                                        Entry::new(sanitize_line(&f))
                                            .field("font", Value::Str(sanitize_line(&f))),
                                    ]);
                                }
                            }
                        }
                    }
                }
            }
            None
        }
        _ => None,
    };

    match font {
        Some(f) if !f.is_empty() => Ok(vec![
            Entry::new(sanitize_line(&f)).field("font", Value::Str(sanitize_line(&f))),
        ]),
        _ => Err(ModuleError::NotAvailable(
            "terminal font not found".to_string(),
        )),
    }
}
