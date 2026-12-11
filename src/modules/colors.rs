//! `colors`: two rows of eight blocks (normal, bright). Hidden when
//! colours are off. The ANSI codes are data here; the renderer places
//! them verbatim.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::render::color::Color;
use crate::types::{Entry, ModuleError, Value};

fn blocks(base: u8) -> String {
    let mut out = String::new();
    for n in 0..8u8 {
        if n > 0 {
            out.push(' ');
        }
        out.push_str(&Color::Idx(base + n).fg(true));
        out.push_str("\u{2588}\u{2588}\u{2588}"); // ███
        out.push_str(crate::render::color::RESET);
    }
    out
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    if ctx.json_mode {
        // Upstream emits an error object for colors in JSON mode.
        return Err(ModuleError::Unsupported(
            "Unsupported for JSON format".to_string(),
        ));
    }
    if !ctx.colors {
        // Upstream hides this module when colours are off.
        return Err(ModuleError::NotAvailable("colors disabled".to_string()));
    }
    let names: Vec<String> = (0..8).map(|i| name_of(i).to_string()).collect();
    let bright: Vec<String> = (8..16).map(|i| name_of(i).to_string()).collect();
    Ok(vec![
        Entry::new(blocks(0))
            .field("colors", Value::List(names))
            .field("brightColors", Value::List(bright.clone())),
        Entry::new(blocks(8))
            .field("colors", Value::List(Vec::new()))
            .field("brightColors", Value::List(bright)),
    ])
}

fn name_of(i: u32) -> &'static str {
    const NAMES: [&str; 16] = [
        "black",
        "red",
        "green",
        "yellow",
        "blue",
        "magenta",
        "cyan",
        "white",
        "bright_black",
        "bright_red",
        "bright_green",
        "bright_yellow",
        "bright_blue",
        "bright_magenta",
        "bright_cyan",
        "bright_white",
    ];
    NAMES.get(i as usize).copied().unwrap_or("black")
}
