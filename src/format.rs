//! Format string engine.
//!
//! Syntax: `{name}` placeholder, `{{`/`}}` literal braces,
//! `{?name} ... {?}` when the value is present, `{/name} ... {/}` when it
//! is not. Unknown placeholders pass through literally with a warning;
//! output is never re-expanded (injection guard).

use crate::types::Value;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Lit(char),
    Ph(String),
    CondOpen(String),
    CondClose,
    NegOpen(String),
    NegClose,
}

/// Render `format` against `fields`; unknown placeholders are appended to
/// `warnings` (once each).
pub fn render(
    format: &str,
    fields: &[(&'static str, Value)],
    warnings: &mut Vec<String>,
) -> String {
    let chars: Vec<char> = format.chars().collect();
    let toks = tokenize(&chars, warnings);
    let mut out = String::with_capacity(format.len());
    run(&toks, &mut 0, &mut out, fields, warnings, Stop::End);
    out
}

fn tokenize(chars: &[char], warnings: &mut Vec<String>) -> Vec<Tok> {
    let mut toks = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '{' if i + 1 < chars.len() && chars[i + 1] == '{' => {
                toks.push(Tok::Lit('{'));
                i += 2;
            }
            '}' if i + 1 < chars.len() && chars[i + 1] == '}' => {
                toks.push(Tok::Lit('}'));
                i += 2;
            }
            '{' => {
                let mut j = i + 1;
                let mut inner = String::new();
                let mut closed = false;
                while j < chars.len() {
                    if chars[j] == '}' {
                        closed = true;
                        break;
                    }
                    inner.push(chars[j]);
                    j += 1;
                }
                if !closed {
                    // Unclosed brace: emit literally.
                    toks.push(Tok::Lit('{'));
                    i += 1;
                    continue;
                }
                if let Some(name) = inner.strip_prefix('?') {
                    if name.is_empty() {
                        toks.push(Tok::CondClose);
                    } else {
                        toks.push(Tok::CondOpen(name.to_string()));
                    }
                } else if let Some(name) = inner.strip_prefix('/') {
                    if name.is_empty() {
                        toks.push(Tok::NegClose);
                    } else {
                        toks.push(Tok::NegOpen(name.to_string()));
                    }
                } else {
                    toks.push(Tok::Ph(inner));
                }
                i = j + 1;
            }
            c => {
                toks.push(Tok::Lit(c));
                i += 1;
            }
        }
    }
    let _ = warnings;
    toks
}

#[derive(PartialEq, Clone, Copy)]
enum Stop {
    End,
    Cond,
    Neg,
}

fn run(
    toks: &[Tok],
    pos: &mut usize,
    out: &mut String,
    fields: &[(&'static str, Value)],
    warnings: &mut Vec<String>,
    stop: Stop,
) {
    while *pos < toks.len() {
        match &toks[*pos] {
            Tok::Lit(c) => {
                out.push(*c);
                *pos += 1;
            }
            Tok::Ph(name) => {
                if let Some((_, v)) = fields.iter().find(|(n, _)| n == name) {
                    if let Some(text) = v.as_text() {
                        out.push_str(&text);
                    }
                } else if !name.is_empty() {
                    let warn = format!("unknown placeholder {{{name}}}");
                    if !warnings.contains(&warn) {
                        warnings.push(warn);
                    }
                    out.push('{');
                    out.push_str(name);
                    out.push('}');
                }
                *pos += 1;
            }
            Tok::CondOpen(name) => {
                let present = lookup(fields, name).is_some_and(|v| v.is_present());
                *pos += 1;
                let mut inner = String::new();
                run(toks, pos, &mut inner, fields, warnings, Stop::Cond);
                if present {
                    out.push_str(&inner);
                }
            }
            Tok::NegOpen(name) => {
                let present = lookup(fields, name).is_some_and(|v| v.is_present());
                *pos += 1;
                let mut inner = String::new();
                run(toks, pos, &mut inner, fields, warnings, Stop::Neg);
                if !present {
                    out.push_str(&inner);
                }
            }
            Tok::CondClose | Tok::NegClose => {
                let matches = (stop == Stop::Cond && matches!(toks[*pos], Tok::CondClose))
                    || (stop == Stop::Neg && matches!(toks[*pos], Tok::NegClose));
                *pos += 1;
                if matches || stop == Stop::End {
                    return;
                }
            }
        }
    }
    if stop != Stop::End {
        let warn = "unclosed conditional in format string".to_string();
        if !warnings.contains(&warn) {
            warnings.push(warn);
        }
    }
}

fn lookup<'a>(fields: &'a [(&'static str, Value)], name: &str) -> Option<&'a Value> {
    fields.iter().find(|(n, _)| *n == name).map(|(_, v)| v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields() -> Vec<(&'static str, Value)> {
        vec![
            ("name", Value::Str("Intel i5".into())),
            ("cores", Value::Int(8)),
            ("freq", Value::Null),
            ("list", Value::List(vec!["a".into(), "b".into()])),
        ]
    }

    #[test]
    fn placeholders_and_escapes() {
        let mut w = Vec::new();
        assert_eq!(
            render("{name} {{ {cores} }}", &fields(), &mut w),
            "Intel i5 { 8 }"
        );
        assert!(w.is_empty());
    }

    #[test]
    fn conditionals() {
        let mut w = Vec::new();
        assert_eq!(render("{?cores}(8){?}", &fields(), &mut w), "(8)");
        assert_eq!(render("{?freq}never{/}", &fields(), &mut w), "");
        assert_eq!(render("{/freq}absent{/}", &fields(), &mut w), "absent");
        assert_eq!(render("{/cores}no{/}", &fields(), &mut w), "");
        assert_eq!(
            render("{name}{?list}[{list}]{?}", &fields(), &mut w),
            "Intel i5[a, b]"
        );
    }

    #[test]
    fn unknown_and_unclosed() {
        let mut w = Vec::new();
        assert_eq!(render("x{nope}y", &fields(), &mut w), "x{nope}y");
        assert!(w.iter().any(|s| s.contains("unknown placeholder")));
        let mut w2 = Vec::new();
        assert_eq!(render("{?cores}oops", &fields(), &mut w2), "oops");
        assert!(w2.iter().any(|s| s.contains("unclosed")));
        let mut w3 = Vec::new();
        assert_eq!(render("{unclosed", &fields(), &mut w3), "{unclosed");
    }

    #[test]
    fn no_reexpansion() {
        let mut w = Vec::new();
        let f = vec![("name", Value::Str("{cores}".to_string()))];
        assert_eq!(render("[{name}]", &f, &mut w), "[{cores}]");
    }
}
