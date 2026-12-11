//! Layout: merge logo lines and info lines into the final stdout stream.

use crate::logo::PreparedLogo;
use crate::modules::{ModuleOptions, ModuleOutcome};
use crate::render::color::{Color, RESET};
use crate::render::width::display_width;
use crate::types::Entry;
use std::io::Write;

pub struct RenderOptions {
    pub colors: bool,
    pub separator: String,
    pub key_color: Option<Color>,
    pub title_color: Option<Color>,
    pub width: Option<usize>,
}

struct InfoLine {
    /// None = no key column (title/break/colors lines).
    key: Option<String>,
    text: String,
    /// The title line is coloured as a whole with the title colour.
    title: bool,
}

fn entry_texts(entry: &Entry, opts: &ModuleOptions) -> Vec<String> {
    let mut warnings = Vec::new();
    let text = match &opts.format {
        Some(fmt) if opts.format.as_deref() != Some("") => {
            let rendered = crate::format::render(fmt, &entry.fields, &mut warnings);
            if warnings.is_empty() {
                rendered
            } else {
                entry.default_text.clone()
            }
        }
        _ => entry.default_text.clone(),
    };
    vec![text]
}

fn entry_key(def_name: &str, default_key: &str, entry: &Entry, opts: &ModuleOptions) -> String {
    let _ = def_name;
    entry
        .key_override()
        .map(String::from)
        .or_else(|| opts.key.clone())
        .unwrap_or_else(|| default_key.to_string())
}

/// Build the info lines from module outcomes; missing modules are hidden.
fn info_lines(outcomes: &[ModuleOutcome], opts: &RenderOptions) -> Vec<InfoLine> {
    let mut lines = Vec::new();
    for outcome in outcomes {
        let Ok(entries) = &outcome.result else {
            continue;
        };
        let def = outcome.def;
        let keyless = def.name == "title"
            || def.name == "break"
            || def.name == "colors"
            || def.name == "separator";
        for entry in entries {
            for text in entry_texts(entry, &outcome.options) {
                if def.name == "break" {
                    lines.push(InfoLine {
                        key: None,
                        text: String::new(),
                        title: false,
                    });
                    continue;
                }
                if keyless {
                    lines.push(InfoLine {
                        key: None,
                        text,
                        title: def.name == "title",
                    });
                    continue;
                }
                lines.push(InfoLine {
                    key: Some(entry_key(
                        def.name,
                        def.default_key,
                        entry,
                        &outcome.options,
                    )),
                    text,
                    title: false,
                });
            }
        }
    }
    let _ = opts;
    lines
}

/// Render text mode into `out`. Logo sits beside the info block when the
/// terminal is wide enough, above it otherwise.
pub fn render_text(
    outcomes: &[ModuleOutcome],
    logo: &PreparedLogo,
    logo_colors: &[String],
    opts: &RenderOptions,
    out: &mut dyn Write,
) -> std::io::Result<()> {
    let lines = info_lines(outcomes, opts);

    let mut built: Vec<String> = Vec::new();
    for line in &lines {
        let mut s = String::new();
        match &line.key {
            Some(key) => {
                // Upstream does not align keys; each line is `key: value`.
                let color = opts
                    .key_color
                    .unwrap_or(crate::render::color::DEFAULT_KEY_COLOR);
                s.push_str(&color.fg(opts.colors));
                s.push_str(key);
                if opts.colors {
                    s.push_str(RESET);
                }
                s.push_str(&opts.separator);
                s.push_str(&line.text);
            }
            None if line.title => {
                let color = opts
                    .title_color
                    .unwrap_or(crate::render::color::DEFAULT_TITLE_COLOR);
                s.push_str(&color.fg(opts.colors));
                s.push_str(&line.text);
                if opts.colors {
                    s.push_str(RESET);
                }
            }
            None => s.push_str(&line.text),
        }
        built.push(s);
    }

    // Side-by-side when the terminal is wide enough.
    let term_width = opts.width.unwrap_or(80);
    let side_by_side = !logo_colors.is_empty() && logo.width > 0 && term_width >= logo.width + 24;

    if side_by_side {
        let gap = " ".repeat(4);
        let n = built.len().max(logo_colors.len());
        for i in 0..n {
            let left = logo_colors.get(i).cloned().unwrap_or_default();
            let left_pad = " ".repeat(logo.width.saturating_sub(display_width(&left)));
            let right = built.get(i).cloned().unwrap_or_default();
            if left.is_empty() && right.is_empty() {
                continue;
            }
            writeln!(out, "{left}{left_pad}{gap}{right}")?;
        }
    } else {
        if !logo_colors.is_empty() {
            for l in logo_colors.iter() {
                writeln!(out, "{l}")?;
            }
            writeln!(out)?;
        }
        for l in built.iter() {
            writeln!(out, "{l}")?;
        }
    }
    Ok(())
}

/// JSON mode: one object per module outcome, error objects for failures.
/// Upstream quirks reproduced: empty results become `"result": []`,
/// single-`result`-field modules emit the scalar directly, and modules
/// marked `jsonEmpty` (e.g. swap with no swap) also emit `[]`.
pub fn render_json(outcomes: &[ModuleOutcome], out: &mut dyn Write) -> std::io::Result<()> {
    use crate::render::json::{escape_json, value_to_json};
    use crate::types::Value;
    let items: Vec<String> = outcomes
        .iter()
        .map(|o| {
            let ty = escape_json(o.def.json_type);
            match &o.result {
                Ok(entries) if entries.is_empty() => format!("{{\"type\":{ty},\"result\":[]}}"),
                Ok(entries)
                    if entries.iter().any(|e| {
                        e.key_args
                            .iter()
                            .any(|(k, v)| *k == "jsonEmpty" && *v == Value::Bool(true))
                    }) =>
                {
                    format!("{{\"type\":{ty},\"result\":[]}}")
                }
                Ok(entries)
                    if entries.len() == 1
                        && entries[0].fields.len() == 1
                        && entries[0].fields[0].0 == "result"
                        && !o.def.json_list =>
                {
                    format!(
                        "{{\"type\":{ty},\"result\":{}}}",
                        value_to_json(&entries[0].fields[0].1)
                    )
                }
                Ok(entries) if entries.len() == 1 && !o.def.json_list => {
                    format!(
                        "{{\"type\":{ty},\"result\":{}}}",
                        crate::render::json::fields_to_json(&entries[0].fields)
                    )
                }
                Ok(entries) => {
                    let inner: Vec<String> = entries
                        .iter()
                        .map(|e| crate::render::json::fields_to_json(&e.fields))
                        .collect();
                    format!("{{\"type\":{ty},\"result\":[{}]}}", inner.join(","))
                }
                Err(e) => format!(
                    "{{\"type\":{ty},\"error\":{}}}",
                    escape_json(&e.to_string())
                ),
            }
        })
        .collect();
    writeln!(out, "[{}]", items.join(","))
}

/// --stat: one line per module with duration and failure reason.
pub fn render_stat(outcomes: &[ModuleOutcome], out: &mut dyn Write) -> std::io::Result<()> {
    for o in outcomes {
        let status = match &o.result {
            Ok(_) => "ok".to_string(),
            Err(e) => format!("error: {e}"),
        };
        writeln!(
            out,
            "{:>14}: {:>7.1} ms ({})",
            o.def.name,
            o.duration_us as f64 / 1000.0,
            status
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::ModuleDef;
    use crate::types::{Entry, ModuleError};

    fn fake_def(name: &'static str, key: &'static str) -> ModuleDef {
        ModuleDef {
            name,
            json_type: "X",
            default_key: key,
            slow: false,
            json_list: false,
            detect: |_c, _o| unimplemented!(),
        }
    }

    fn outcome(def: &'static ModuleDef, entries: Vec<Entry>) -> ModuleOutcome {
        ModuleOutcome {
            def,
            options: ModuleOptions::default(),
            result: Ok(entries),
            duration_us: 10,
        }
    }

    #[test]
    fn keys_align_and_errors_hidden() {
        let os = Box::leak(Box::new(fake_def("os", "OS")));
        let kernel = Box::leak(Box::new(fake_def("kernel", "Kernel")));
        let broken = Box::leak(Box::new(fake_def("broken", "B")));
        let outcomes = vec![
            outcome(os, vec![Entry::new("Test OS x86_64")]),
            outcome(kernel, vec![Entry::new("Linux 6.6")]),
            ModuleOutcome {
                def: broken,
                options: ModuleOptions::default(),
                result: Err(ModuleError::NotAvailable("nope".into())),
                duration_us: 5,
            },
        ];
        let opts = RenderOptions {
            colors: false,
            separator: ": ".into(),
            key_color: None,
            title_color: None,
            width: Some(80),
        };
        let lines = info_lines(&outcomes, &opts);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].key.as_deref(), Some("OS"));
        assert_eq!(lines[0].text, "Test OS x86_64");
        let mut buf: Vec<u8> = Vec::new();
        render_text(&outcomes, &PreparedLogo::none(), &[], &opts, &mut buf).unwrap();
        let text = String::from_utf8(buf).unwrap();
        assert!(text.contains("OS: Test OS x86_64"), "{text}");
        assert!(text.contains("Kernel: Linux 6.6"), "{text}");
        assert!(!text.contains("nope"));
    }

    #[test]
    fn json_mode() {
        let def = Box::leak(Box::new(fake_def("os", "OS")));
        let outcomes = vec![outcome(
            def,
            vec![Entry::new("x").field("prettyName", crate::types::Value::Str("Test".into()))],
        )];
        let mut buf: Vec<u8> = Vec::new();
        render_json(&outcomes, &mut buf).unwrap();
        let text = String::from_utf8(buf).unwrap();
        assert_eq!(
            text.trim(),
            r#"[{"type":"X","result":{"prettyName":"Test"}}]"#
        );
    }
}
