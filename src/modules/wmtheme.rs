//! `wmtheme`: KDE widgetStyle, GNOME window-manager theme via gsettings.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::modules::gtk;
use crate::types::{Entry, ModuleError, Value};

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    if let Some(v) = gtk::kde_setting(ctx, "KDE", "widgetStyle") {
        return Ok(vec![Entry::new(v.clone()).field("theme", Value::Str(v))]);
    }
    let is_gnome = ctx
        .env_str("XDG_CURRENT_DESKTOP")
        .map(|d| d.to_lowercase().contains("gnome"))
        .unwrap_or(false);
    if is_gnome && gtk::has_display_session(ctx) {
        if let Some(v) = gtk::gsettings("org.gnome.desktop.wm.preferences", "theme") {
            return Ok(vec![Entry::new(v.clone()).field("theme", Value::Str(v))]);
        }
    }
    Err(ModuleError::NotAvailable(
        "window manager theme not found".to_string(),
    ))
}
