//! `font`: GTK default font name (raw string, e.g. "Cantarell 11").

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::modules::gtk;
use crate::types::{Entry, ModuleError, Value};

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    if let Some(v) = gtk::gtk_setting(ctx, "gtk-font-name") {
        return Ok(vec![Entry::new(v.clone()).field("font", Value::Str(v))]);
    }
    if gtk::has_display_session(ctx)
        && let Some(v) = gtk::gsettings("org.gnome.desktop.interface", "font-name")
    {
        return Ok(vec![Entry::new(v.clone()).field("font", Value::Str(v))]);
    }
    Err(ModuleError::NotAvailable("font not found".to_string()))
}
