//! `title`: user@host; JSON matches upstream keys exactly.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::sys::{hostname, passwd};
use crate::types::{Entry, ModuleError, Value};
use crate::util::sanitize::sanitize_line;

/// Shared with `separator`: the would-be title text.
pub fn title_string(ctx: &Context) -> String {
    let uid = passwd::current_uid();
    let user = passwd::passwd_entry(uid)
        .map(|p| p.name)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| ctx.env_str("USER").unwrap_or_else(|| uid.to_string()));
    let mut host = hostname::get_hostname();
    if host.is_empty() {
        host = ctx.env_str("HOSTNAME").unwrap_or_default();
    }
    // Upstream truncates the host at the first dot unless fqdn is set.
    let host = host.split('.').next().unwrap_or("").to_string();
    format!("{}@{}", sanitize_line(&user), sanitize_line(&host))
}

/// Home directory with the trailing slash upstream keeps.
fn with_trailing_slash(path: &str) -> String {
    let path = sanitize_line(path);
    if path.is_empty() || path.ends_with('/') {
        path
    } else {
        format!("{path}/")
    }
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let uid = passwd::current_uid();
    let entry = passwd::passwd_entry(uid);
    let user = entry
        .as_ref()
        .map(|p| p.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| ctx.env_str("USER").unwrap_or_else(|| uid.to_string()));
    let full_user = entry
        .as_ref()
        .map(|p| sanitize_line(&p.full_name))
        .unwrap_or_default();
    let login_shell = entry.map(|p| p.shell.clone()).unwrap_or_default();
    let host = hostname::get_hostname();
    let home = ctx.env_str("HOME").unwrap_or_default();
    let exe_path = std::fs::read_link("/proc/self/exe")
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let cwd = std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let title = title_string(ctx);
    Ok(vec![
        Entry::new(title)
            .field("userId", Value::Int(uid as i64))
            .field("userName", Value::Str(sanitize_line(&user)))
            .field("fullUserName", Value::Str(full_user))
            .field("hostName", Value::Str(sanitize_line(&host)))
            .field("homeDir", Value::Str(with_trailing_slash(&home)))
            .field("exePath", Value::Str(sanitize_line(&exe_path)))
            .field("userShell", Value::Str(sanitize_line(&login_shell)))
            .field("pid", Value::Int(std::process::id() as i64))
            .field("cwd", Value::Str(sanitize_line(&cwd))),
    ])
}
