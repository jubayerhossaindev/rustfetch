//! `os`: /etc/os-release then /usr/lib/os-release; arch appended when not
//! already contained (upstream behaviour).

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::{read_bounded_lossy, read_trimmed};
use crate::util::sanitize::sanitize_line;

const LIMIT: u64 = 64 * 1024;

/// Parse os-release key/values with quote stripping and escapes.
pub fn parse_os_release(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        out.push((
            key.trim().to_string(),
            strip_quotes(&unescape_os_release(value.trim())),
        ));
    }
    out
}

/// os-release escapes: `\$` `\"` `\`` `\\` (others pass through).
fn unescape_os_release(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.peek() {
                Some('"') | Some('`') | Some('$') | Some('\\') => out.push(chars.next().unwrap()),
                Some(_) => {
                    let n = chars.next().unwrap();
                    if n == 'n' {
                        out.push('\n');
                    } else {
                        out.push('\\');
                        out.push(n);
                    }
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn strip_quotes(s: &str) -> String {
    let s = s.trim();
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

pub fn lookup<'a>(kv: &'a [(String, String)], key: &str) -> Option<&'a str> {
    kv.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let mut content: Option<String> = None;
    let mut last_err: Option<ModuleError> = None;
    for rel in ["etc/os-release", "usr/lib/os-release"] {
        let path = ctx.path(rel);
        match read_bounded_lossy(&path, LIMIT) {
            Ok(text) => {
                content = Some(text);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => last_err = Some(ModuleError::from_io(&path, e)),
        }
    }
    let content = match content {
        Some(c) => c,
        None => {
            return Err(last_err
                .unwrap_or_else(|| ModuleError::NotAvailable("os-release not found".to_string())));
        }
    };

    let kv: Vec<(String, String)> = parse_os_release(&content);

    let get = |key: &str| -> Option<String> {
        lookup(&kv, key)
            .filter(|v| !v.is_empty())
            .map(sanitize_line)
    };
    let name = get("NAME").unwrap_or_else(|| "Linux".to_string());
    let mut pretty = get("PRETTY_NAME").unwrap_or_default();
    let codename = get("VERSION_CODENAME").unwrap_or_default();
    let mut version_id = get("VERSION_ID").unwrap_or_default();

    // Debian: upstream replaces the version with /etc/debian_version and
    // rebuilds PRETTY_NAME as "{NAME} {version} ({codename})".
    if get("ID").as_deref() == Some("debian") {
        if let Ok(deb) = read_trimmed(&ctx.path("etc/debian_version"), 256) {
            let deb = sanitize_line(&deb);
            if !deb.is_empty() {
                version_id = deb.clone();
                pretty = if codename.is_empty() {
                    format!("{name} {deb}")
                } else {
                    format!("{name} {deb} ({codename})")
                };
            }
        }
    }
    if pretty.is_empty() {
        pretty = if codename.is_empty() {
            format!("{name} {version_id}")
        } else {
            format!("{name} {version_id} ({codename})")
        };
    }

    let arch = crate::sys::uname::uname()
        .map(|u| u.machine)
        .unwrap_or_default();
    let arch = sanitize_line(&arch);

    let mut text = pretty.clone();
    if !arch.is_empty() && !text.to_lowercase().contains(&arch.to_lowercase()) {
        text.push(' ');
        text.push_str(&arch);
    }

    // JSON result: upstream field names and order (tag 2.72.0 oracle).
    let entry = Entry::new(text)
        .field("buildID", Value::Str(get("BUILD_ID").unwrap_or_default()))
        .field("codename", Value::Str(codename))
        .field("id", Value::Str(get("ID").unwrap_or_default()))
        .field("idLike", Value::Str(get("ID_LIKE").unwrap_or_default()))
        .field("name", Value::Str(name))
        .field("prettyName", Value::Str(pretty))
        .field("variant", Value::Str(get("VARIANT").unwrap_or_default()))
        .field(
            "variantID",
            Value::Str(get("VARIANT_ID").unwrap_or_default()),
        )
        .field("version", Value::Str(get("VERSION").unwrap_or_default()))
        .field("versionID", Value::Str(version_id));
    Ok(vec![entry])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_release_parsing() {
        let kv = parse_os_release(
            "NAME=\"Ubuntu\"\n# comment\nID=ubuntu\nID_LIKE=debian\nPRETTY_NAME=\"Quoted \\\"inner\\\"\"",
        );
        assert_eq!(lookup(&kv, "NAME"), Some("Ubuntu"));
        assert_eq!(lookup(&kv, "ID"), Some("ubuntu"));
        assert_eq!(lookup(&kv, "PRETTY_NAME"), Some("Quoted \"inner\""));
    }
}
