//! `terminal`: first terminal process in the parent chain, then env
//! fallbacks (TERM_PROGRAM, TERM). JSON shape matches upstream.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::modules::shell::process_identity;
use crate::types::{Entry, ModuleError, Value};
use crate::util::process::walk_ancestors;
use crate::util::sanitize::sanitize_line;

const WRAPPERS: &[&str] = &[
    "sudo",
    "su",
    "doas",
    "script",
    "setsid",
    "unshare",
    "nsenter",
    "strace",
    "ltrace",
    "nice",
    "nohup",
    "watch",
    "timeout",
    "stdbuf",
    "env",
    "flock",
    "ionice",
    "taskset",
    "rustfetch",
];

const SHELLS: &[&str] = &[
    "bash",
    "zsh",
    "fish",
    "dash",
    "sh",
    "ash",
    "ksh",
    "mksh",
    "tcsh",
    "csh",
    "nushell",
    "nu",
    "elvish",
    "xonsh",
    "pwsh",
    "powershell",
    "oil",
    "osh",
    "yash",
];

const TERM_PROGRAM_MAP: &[(&str, &str)] = &[
    ("ghostty", "ghostty"),
    ("WezTerm", "WezTerm"),
    ("vscode", "VS Code"),
    ("iTerm.app", "iTerm2"),
    ("Apple_Terminal", "Apple Terminal"),
    ("Hyper", "Hyper"),
    ("kitty", "kitty"),
];

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let start = ctx
        .env_str("RUSTFETCH_TEST_PID")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_else(std::process::id);
    let chain = walk_ancestors(ctx, start, 32);
    let mut terminal: Option<crate::util::process::ProcStat> = None;
    for stat in &chain {
        if WRAPPERS.contains(&stat.comm.as_str()) {
            continue;
        }
        if SHELLS.contains(&stat.comm.as_str()) {
            continue;
        }
        terminal = Some(stat.clone());
        break;
    }

    let (name, stat) = if let Some(stat) = terminal {
        (stat.comm.clone(), Some(stat))
    } else {
        let from_env = ctx
            .env_str("TERM_PROGRAM")
            .and_then(|program| {
                TERM_PROGRAM_MAP
                    .iter()
                    .find(|(k, _)| *k == program)
                    .map(|(_, v)| v.to_string())
                    .or(Some(program))
            })
            .or_else(|| {
                let term = ctx.env_str("TERM").unwrap_or_default();
                let term = sanitize_line(&term);
                if term.is_empty() || term == "dumb" {
                    return None;
                }
                Some(match term.as_str() {
                    "xterm-kitty" => "kitty".to_string(),
                    _ => {
                        let base = term.split('-').next().unwrap_or("").to_string();
                        if base.is_empty() { term.clone() } else { base }
                    }
                })
            });
        match from_env {
            Some(n) if !n.is_empty() => (n, None),
            _ => {
                return Err(ModuleError::NotAvailable(
                    "terminal not detected".to_string(),
                ));
            }
        }
    };
    let name = sanitize_line(&name);

    let identity = process_identity(ctx);
    // Upstream terminal exe fields come from argv[0] of the process.
    let (exe_path, exe) = match &stat {
        Some(s) => {
            let argv0 = std::fs::read(format!("/proc/{}/cmdline", s.pid))
                .ok()
                .and_then(|bytes| {
                    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                    let arg = String::from_utf8_lossy(&bytes[..end]).into_owned();
                    if arg.is_empty() { None } else { Some(arg) }
                })
                .map(|a| a.rsplit('/').next().unwrap_or("").to_string())
                .unwrap_or_default();
            let path = std::fs::read_link(format!("/proc/{}/exe", s.pid))
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            (path, argv0)
        }
        None => (String::new(), String::new()),
    };
    let tty = stat.map(|s| s.tty_nr).unwrap_or(0);
    Ok(vec![
        Entry::new(name.clone())
            .field("processName", Value::Str(name.clone()))
            .field(
                "exe",
                Value::Str(if exe.is_empty() {
                    name.clone()
                } else {
                    sanitize_line(&exe)
                }),
            )
            .field(
                "exeName",
                Value::Str(if exe.is_empty() {
                    name.clone()
                } else {
                    sanitize_line(&exe)
                }),
            )
            .field("exePath", Value::Str(sanitize_line(&exe_path)))
            .field("pid", Value::Int(identity.pid as i64))
            .field("ppid", Value::Int(identity.ppid as i64))
            .field("prettyName", Value::Str(name.clone()))
            .field("version", Value::Str(String::new()))
            .field(
                "tty",
                Value::Str(if tty == 0 {
                    String::new()
                } else {
                    format!("{tty}")
                }),
            ),
    ])
}
