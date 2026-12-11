//! `kernel`: uname(2) -> sysname release.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::sanitize::sanitize_line;

pub fn detect(_ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let info = crate::sys::uname::uname().map_err(ModuleError::Io)?;
    let page = crate::sys::misc::page_size();
    let text = format!(
        "{} {}",
        sanitize_line(&info.sysname),
        sanitize_line(&info.release)
    );
    Ok(vec![
        Entry::new(text)
            .field("architecture", Value::Str(sanitize_line(&info.machine)))
            .field("name", Value::Str(sanitize_line(&info.sysname)))
            .field("release", Value::Str(sanitize_line(&info.release)))
            .field("version", Value::Str(sanitize_line(&info.version)))
            .field("pageSize", Value::Int(page)),
    ])
}
