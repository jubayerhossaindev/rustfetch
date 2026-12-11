//! `shell`: walk the /proc parent chain past wrappers, first shell wins;
//! fallback to the passwd login shell; version via fixed-argv subprocess.
//! JSON shape matches upstream: exe/exeName/exePath/pid/ppid/processName/
//! prettyName/version/tty.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::types::{Entry, ModuleError, Value};
use crate::util::process::walk_ancestors;
use crate::util::sanitize::sanitize_line;
use crate::util::subprocess::run_captured;
use std::time::Duration;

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
    "tmux",
    "screen",
    "byobu",
    "dvtm",
    "abduco",
    "dtach",
    "hyfetch",
    "fastfetch",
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
    "busybox",
];

/// Extract the version token from `<shell> --version` first line.
pub fn parse_version(first_line: &str) -> Option<String> {
    let tokens: Vec<&str> = first_line.split_whitespace().collect();
    if let Some(idx) = tokens
        .iter()
        .position(|t| t.eq_ignore_ascii_case("version"))
    {
        if let Some(v) = tokens.get(idx + 1) {
            let v = v.split('(').next().unwrap_or(v);
            if v.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                return Some(v.to_string());
            }
        }
    }
    // zsh style: "zsh 5.9 (x86_64-pc-linux-gnu)"
    tokens
        .iter()
        .find(|t| t.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .map(|t| (*t).to_string())
}

/// Extract the version from the shell binary itself, like upstream:
/// bash embeds "@(#)Bash version 5.2.37(1)-release", zsh "zsh 5.9 (...)".
pub fn extract_binary_version(shell: &str, exe_path: &str) -> Option<String> {
    if exe_path.is_empty() {
        return None;
    }
    // Byte-level scan: the binary contains invalid UTF-8 and a full lossy
    // String conversion would cost several milliseconds.
    let bytes =
        crate::util::bounded::read_bounded(std::path::Path::new(exe_path), 4 * 1024 * 1024).ok()?;
    let marker: &[u8] = match shell {
        "bash" => b"@(#)Bash version ",
        "zsh" => b"zsh 5", // zsh embeds "zsh 5.9 (x86_64-pc-linux-gnu)"
        _ => return None,
    };
    let pos = bytes.windows(marker.len()).position(|w| w == marker)?;
    let rest = &bytes[pos + marker.len()..(pos + marker.len() + 48).min(bytes.len())];
    let end = rest
        .iter()
        .position(|&b| b == b'(' || b == b' ' || b == b'\n')
        .unwrap_or(rest.len());
    let v = String::from_utf8_lossy(&rest[..end]).trim().to_string();
    let valid = match shell {
        "bash" => !v.is_empty(),
        _ => v.chars().next().is_some_and(|c| c.is_ascii_digit()),
    };
    valid.then_some(v)
}

/// Process identity shared with the terminal module.
pub struct ProcessIdentity {
    pub process_name: String,
    pub exe_path: String,
    pub pid: u32,
    pub ppid: u32,
    pub tty_nr: u64,
}

pub fn process_identity(ctx: &Context) -> ProcessIdentity {
    let start = ctx
        .env_str("RUSTFETCH_TEST_PID")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_else(std::process::id);
    let chain = walk_ancestors(ctx, start, 32);
    let first = chain.first().cloned();
    let stat = first.unwrap_or(crate::util::process::ProcStat {
        pid: start,
        comm: String::new(),
        ppid: 0,
        tty_nr: 0,
    });
    let exe_path = std::fs::read_link(format!("/proc/{}/exe", stat.pid))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    ProcessIdentity {
        process_name: stat.comm,
        exe_path: sanitize_line(&exe_path),
        pid: stat.pid,
        ppid: stat.ppid,
        tty_nr: stat.tty_nr,
    }
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let start = ctx
        .env_str("RUSTFETCH_TEST_PID")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_else(std::process::id);
    let chain = walk_ancestors(ctx, start, 32);
    let mut shell: Option<crate::util::process::ProcStat> = None;
    for stat in &chain {
        if WRAPPERS.contains(&stat.comm.as_str()) {
            continue;
        }
        if SHELLS.contains(&stat.comm.as_str()) {
            shell = Some(stat.clone());
            break;
        }
        break; // first non-wrapper, non-shell process: stop
    }
    let shell = match shell {
        Some(s) => s,
        None => {
            // Fallback: passwd login shell basename.
            use crate::sys::passwd;
            let login = passwd::passwd_entry(passwd::current_uid())
                .map(|p| p.shell)
                .unwrap_or_default();
            let base = login.rsplit('/').next().unwrap_or("").to_string();
            if base.is_empty() {
                return Err(ModuleError::NotAvailable("shell not detected".to_string()));
            }
            crate::util::process::ProcStat {
                pid: start,
                comm: base,
                ppid: 0,
                tty_nr: 0,
            }
        }
    };

    let shell_name = shell.comm.clone();
    // Version: extract from the binary like upstream (no spawn), then fall
    // back to a bounded `--version` run.
    let exe = std::fs::read_link(format!("/proc/{}/exe", shell.pid))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let version = extract_binary_version(&shell_name, &exe).or_else(|| {
        let argv: Vec<&str> = vec![shell_name.as_str(), "--version"];
        run_captured(&argv, Duration::from_millis(300))
            .and_then(|out| out.lines().next().map(String::from))
            .and_then(|line| parse_version(&line))
    });

    let text = sanitize_line(&match &version {
        Some(v) => format!("{} {}", shell_name, v),
        None => shell_name.clone(),
    });
    let exe_path = std::fs::read_link(format!("/proc/{}/exe", shell.pid))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(vec![
        Entry::new(text)
            .field("exe", Value::Str(format!("/bin/{shell_name}")))
            .field("exeName", Value::Str(sanitize_line(&shell_name)))
            .field("exePath", Value::Str(sanitize_line(&exe_path)))
            .field("pid", Value::Int(shell.pid as i64))
            .field("ppid", Value::Int(shell.ppid as i64))
            .field("processName", Value::Str(sanitize_line(&shell_name)))
            .field("prettyName", Value::Str(sanitize_line(&shell_name)))
            .field(
                "version",
                Value::Str(
                    version
                        .clone()
                        .map(|v| sanitize_line(&v))
                        .unwrap_or_default(),
                ),
            )
            .field("tty", Value::Int(shell.tty_nr as i64)),
    ])
}
