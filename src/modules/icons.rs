//! `icons`: GTK icon theme name.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::modules::gtk;
use crate::types::{Entry, ModuleError, Value};

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    if let Some(v) = gtk::gtk_setting(ctx, "gtk-icon-theme-name") {
        return Ok(vec![Entry::new(v.clone()).field("icons", Value::Str(v))]);
    }
    if gtk::has_display_session(ctx)
        && let Some(v) = gtk::gsettings("org.gnome.desktop.interface", "icon-theme")
    {
        return Ok(vec![Entry::new(v.clone()).field("icons", Value::Str(v))]);
    }
    Err(ModuleError::NotAvailable(
        "icon theme not found".to_string(),
    ))
}
