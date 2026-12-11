//! `theme`: GTK theme name (gtk-4 -> gtk-3 -> gtkrc-2.0 -> gsettings).

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::modules::gtk;
use crate::types::{Entry, ModuleError, Value};

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    if let Some(v) = gtk::gtk_setting(ctx, "gtk-theme-name") {
        return Ok(vec![Entry::new(v.clone()).field("theme", Value::Str(v))]);
    }
    if gtk::has_display_session(ctx)
        && let Some(v) = gtk::gsettings("org.gnome.desktop.interface", "gtk-theme")
    {
        return Ok(vec![Entry::new(v.clone()).field("theme", Value::Str(v))]);
    }
    Err(ModuleError::NotAvailable("theme not found".to_string()))
}
