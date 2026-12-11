//! Hand written argument parser. No external dependencies.
//!
//! Exit code contract: usage errors are `AppError::Cli` -> exit 2.

use crate::error::AppError;
use std::ffi::OsString;
use std::path::PathBuf;

pub const VERSION: &str = concat!("rustfetch ", env!("CARGO_PKG_VERSION"));

pub const HELP: &str = "\
rustfetch - fast, small and safe system information tool (Linux)

Usage: rustfetch [OPTIONS]

Options:
  -c, --config <PATH|none>   Config file; 'none' skips config lookup entirely
  -s, --structure <a:b:c>    Select and order modules
  -l, --logo <NAME|PATH|none>  Builtin logo by name, a text file, or none
      --format <text|json>   Output format (default: text)
      --gen-config [PATH]    Write a commented example config; never overwrites
      --print-structure      Print the default module structure and exit
      --pipe <true|false>    Force pipe mode (no colours/escapes) or force colours
      --stat                 Print per-module timings and failures to stderr
  -h, --help                 Show this help
  -V, --version              Show version

Exit codes:
  0  success
  1  config/runtime error
  2  invalid arguments

Docs: https://github.com/jubayerhossain/rustfetch";

const LONG_FLAGS: &[&str] = &[
    "config",
    "structure",
    "logo",
    "format",
    "gen-config",
    "print-structure",
    "pipe",
    "stat",
    "help",
    "version",
];
const SHORT_FLAGS: &[&str] = &["c", "s", "l", "h", "V"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Clone, Debug)]
pub enum LogoOpt {
    Auto,
    Name(String),
    Path(PathBuf),
    None,
}

#[derive(Clone, Debug)]
pub enum ConfigOpt {
    Default,
    Path(PathBuf),
    None,
}

#[derive(Debug)]
pub struct CliOptions {
    pub config: ConfigOpt,
    pub structure: Option<Vec<String>>,
    pub logo: LogoOpt,
    pub format: OutputFormat,
    pub pipe: Option<bool>,
    pub stat: bool,
}

#[derive(Debug)]
pub enum Action {
    Run(Box<CliOptions>),
    Help,
    Version,
    GenConfig(Option<PathBuf>),
    PrintStructure,
}

pub fn parse(args: &[OsString]) -> Result<Action, AppError> {
    let mut opts = CliOptions {
        config: ConfigOpt::Default,
        structure: None,
        logo: LogoOpt::Auto,
        format: OutputFormat::Text,
        pipe: None,
        stat: false,
    };
    let mut i = 0usize;
    while i < args.len() {
        let raw = args[i].to_string_lossy().into_owned();
        i += 1;
        let (name, inline) = if let Some(rest) = raw.strip_prefix("--") {
            match rest.split_once('=') {
                Some((n, v)) => (n.to_string(), Some(v.to_string())),
                None => (rest.to_string(), None),
            }
        } else if raw.len() > 1 && raw.starts_with('-') {
            (raw[1..].to_string(), None)
        } else {
            return Err(AppError::Cli(format!(
                "unexpected argument '{raw}'; rustfetch accepts options only, see --help"
            )));
        };

        match name.as_str() {
            "h" | "help" => return Ok(Action::Help),
            "V" | "version" => return Ok(Action::Version),
            "c" | "config" => {
                let v = next_value(args, &mut i, inline, &name)?;
                opts.config = if v == "none" {
                    ConfigOpt::None
                } else {
                    ConfigOpt::Path(PathBuf::from(v))
                };
            }
            "s" | "structure" => {
                let v = next_value(args, &mut i, inline, &name)?;
                let parts: Vec<String> = v.split(':').map(|s| s.trim().to_string()).collect();
                if parts.is_empty() || parts.iter().any(|p| p.is_empty()) {
                    return Err(AppError::Cli(format!(
                        "invalid structure '{v}': module names must be separated by ':' with no empty parts"
                    )));
                }
                opts.structure = Some(parts);
            }
            "l" | "logo" => {
                let v = next_value(args, &mut i, inline, &name)?;
                opts.logo = match v.as_str() {
                    "none" => LogoOpt::None,
                    _ if v.contains('/') || v.ends_with(".txt") => LogoOpt::Path(PathBuf::from(v)),
                    _ => LogoOpt::Name(v),
                };
            }
            "format" => {
                let v = next_value(args, &mut i, inline, &name)?;
                opts.format = match v.as_str() {
                    "text" => OutputFormat::Text,
                    "json" => OutputFormat::Json,
                    other => {
                        return Err(AppError::Cli(format!(
                            "invalid value '{other}' for --format; expected 'text' or 'json'"
                        )));
                    }
                };
            }
            "pipe" => {
                let v = next_value(args, &mut i, inline, &name)?;
                opts.pipe = match v.as_str() {
                    "true" => Some(true),
                    "false" => Some(false),
                    other => {
                        return Err(AppError::Cli(format!(
                            "invalid value '{other}' for --pipe; expected 'true' or 'false'"
                        )));
                    }
                };
            }
            "stat" => opts.stat = true,
            "print-structure" => return Ok(Action::PrintStructure),
            "gen-config" => {
                let path = match inline {
                    Some(v) => Some(PathBuf::from(v)),
                    None => {
                        if i < args.len() && !args[i].to_string_lossy().starts_with('-') {
                            let v = args[i].to_string_lossy().into_owned();
                            Some(PathBuf::from(v))
                        } else {
                            None
                        }
                    }
                };
                return Ok(Action::GenConfig(path));
            }
            _ => {
                let hint = if name.len() == 1 {
                    String::new()
                } else {
                    match suggestion(&name) {
                        Some(s) => format!(", did you mean '{s}'?"),
                        None => String::new(),
                    }
                };
                let prefix = if raw.starts_with("--") { "--" } else { "-" };
                return Err(AppError::Cli(format!(
                    "unknown option '{prefix}{name}'{hint}"
                )));
            }
        }
    }
    Ok(Action::Run(Box::new(opts)))
}

fn next_value(
    args: &[OsString],
    i: &mut usize,
    inline: Option<String>,
    flag: &str,
) -> Result<String, AppError> {
    if let Some(v) = inline {
        return Ok(v);
    }
    if *i < args.len() {
        let v = args[*i].to_string_lossy().into_owned();
        *i += 1;
        Ok(v)
    } else {
        Err(AppError::Cli(format!("option '--{flag}' requires a value")))
    }
}

fn known_flag(name: &str) -> bool {
    LONG_FLAGS.contains(&name) || SHORT_FLAGS.contains(&name)
}

pub fn suggestion(name: &str) -> Option<String> {
    if known_flag(name) {
        return None;
    }
    let mut best: Option<(usize, &str)> = None;
    for cand in LONG_FLAGS {
        let d = levenshtein(name, cand);
        if d <= 2 && best.as_ref().is_none_or(|(bd, _)| d < *bd) {
            best = Some((d, cand));
        }
    }
    best.map(|(_, c)| format!("--{c}"))
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for (ai, ca) in a.iter().enumerate() {
        cur[0] = ai + 1;
        for (bi, cb) in b.iter().enumerate() {
            cur[bi + 1] = usize::min(
                usize::min(cur[bi] + 1, prev[bi + 1] + 1),
                prev[bi] + usize::from(ca != cb),
            );
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestion_close_flags() {
        assert_eq!(suggestion("logoo").as_deref(), Some("--logo"));
        assert_eq!(suggestion("strucure").as_deref(), Some("--structure"));
        assert_eq!(suggestion("totally-unknown-thing"), None);
    }

    #[test]
    fn levenshtein_basics() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("logo", "logo"), 0);
    }
}
