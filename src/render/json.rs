//! JSON serialisation (output side). Input-side parsing is in config/jsonc.

use crate::types::Value;

/// Escape a string per RFC 8259 including control characters.
pub fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn value_to_json(v: &Value) -> String {
    match v {
        Value::Str(s) => escape_json(s),
        Value::Int(i) => i.to_string(),
        Value::Float(f) if f.is_finite() => format!("{f}"),
        Value::Float(_) => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::List(items) => {
            let inner: Vec<String> = items.iter().map(|s| escape_json(s)).collect();
            format!("[{}]", inner.join(","))
        }
        Value::Obj(fields) => fields_to_json(fields),
        Value::Null => "null".to_string(),
    }
}

/// Object body from `(key, value)` pairs, e.g. `{"a":1,"b":"x"}`.
pub fn fields_to_json(fields: &[(&'static str, Value)]) -> String {
    let inner: Vec<String> = fields
        .iter()
        .map(|(k, v)| format!("{}:{}", escape_json(k), value_to_json(v)))
        .collect();
    format!("{{{}}}", inner.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_everything() {
        assert_eq!(escape_json("a\"b\\c\nd\te"), "\"a\\\"b\\\\c\\nd\\te\"");
        assert_eq!(escape_json("\x01"), "\"\\u0001\"");
        assert_eq!(escape_json("日本"), "\"日本\"");
    }

    #[test]
    fn values() {
        assert_eq!(value_to_json(&Value::Int(5)), "5");
        assert_eq!(value_to_json(&Value::Bool(true)), "true");
        assert_eq!(value_to_json(&Value::List(vec!["x".into()])), "[\"x\"]");
        assert_eq!(value_to_json(&Value::Null), "null");
    }
}
