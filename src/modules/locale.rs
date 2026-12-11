//! `locale`: LC_ALL -> LANG -> setlocale(LC_TIME) equivalent.
//!
//! Verified against upstream tag 2.72.0 (detection/locale/locale_linux.c):
//! upstream checks LC_ALL, then LANG, then the C library's current LC_TIME
//! setting. rustfetch reads the process environment (LC_ALL, LANG) and falls
//! back to "C" when nothing is set.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::sanitize::sanitize_line;

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let locale = ctx
        .env_str("LC_ALL")
        .filter(|s| !s.is_empty())
        .or_else(|| ctx.env_str("LANG").filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "C".to_string());
    let locale = sanitize_line(&locale);
    Ok(vec![
        Entry::new(locale.clone()).field("result", Value::Str(locale)),
    ])
}
