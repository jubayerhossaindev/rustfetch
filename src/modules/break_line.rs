//! `break`: one blank line; no key, no value; unsupported in JSON.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError};

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    if ctx.json_mode {
        return Err(ModuleError::Unsupported(
            "Unsupported for JSON format".to_string(),
        ));
    }
    Ok(vec![Entry::new("")])
}
