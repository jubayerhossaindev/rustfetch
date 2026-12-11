//! `separator`: dashes filling the title display width.
//!
//! Upstream: length = user width + 1 (@) + host width (first dot trimmed);
//! custom `string`/`times` supported via module options `key` (string) —
//! rustfetch exposes the custom string through the `format` option instead and
//! guards against empty strings (no infinite loop).

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::render::width::display_width;
use crate::types::{Entry, ModuleError};
use crate::util::sanitize::sanitize_line;

pub fn detect(ctx: &Context, opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    if ctx.json_mode {
        return Err(ModuleError::Unsupported(
            "Unsupported for JSON format".to_string(),
        ));
    }
    let title = crate::modules::title::title_string(ctx);
    let length = display_width(&title);
    if length == 0 {
        return Ok(vec![Entry::new("")]);
    }
    let text = match &opts.format {
        Some(custom) => {
            let custom = sanitize_line(custom);
            if custom.is_empty() {
                "-".repeat(length)
            } else {
                let width = display_width(&custom).max(1);
                let mut out = String::new();
                let mut remaining = length;
                while remaining >= width {
                    out.push_str(&custom);
                    remaining -= width;
                }
                if remaining > 0 {
                    // Partial prefix of the custom string.
                    let mut used = 0;
                    for c in custom.chars() {
                        let cw = display_width(&c.to_string());
                        if used + cw > remaining {
                            break;
                        }
                        out.push(c);
                        used += cw;
                    }
                }
                out
            }
        }
        None => "-".repeat(length),
    };
    Ok(vec![Entry::new(text)])
}
