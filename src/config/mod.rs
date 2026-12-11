//! Config discovery and loading.

pub mod jsonc;
pub mod schema;

use crate::cli::ConfigOpt;
use crate::context::Context;
use crate::error::AppError;
use crate::util::bounded::read_bounded;
use schema::{Config, LogoKind};
use std::path::{Path, PathBuf};

/// `$XDG_CONFIG_HOME/rustfetch/config.jsonc`, else `~/.config/rustfetch/config.jsonc`,
/// when it exists.
pub fn default_path(ctx: &Context) -> Option<PathBuf> {
    let base = ctx
        .env_str("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            ctx.env_str("HOME")
                .filter(|s| !s.is_empty())
                .map(|h| PathBuf::from(h).join(".config"))
        })?;
    let path = base.join("rustfetch").join("config.jsonc");
    path.is_file().then_some(path)
}

/// Resolve a config source into a validated [`Config`].
pub fn load(ctx: &Context, opt: &ConfigOpt) -> Result<Config, AppError> {
    match opt {
        ConfigOpt::None => Ok(Config::default()),
        ConfigOpt::Default => match default_path(ctx) {
            Some(path) => load_file(ctx, &path),
            None => Ok(Config::default()),
        },
        ConfigOpt::Path(path) => load_file(ctx, path),
    }
}

fn load_file(ctx: &Context, path: &Path) -> Result<Config, AppError> {
    let bytes = read_bounded(path, jsonc::MAX_CONFIG_BYTES).map_err(|e| AppError::Config {
        message: format!("cannot read config: {e}"),
        path: Some(path.to_path_buf()),
        line: None,
        column: None,
    })?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let parsed = jsonc::parse(&text).map_err(|e| AppError::Config {
        message: e.message,
        path: Some(path.to_path_buf()),
        line: Some(e.line),
        column: Some(e.column),
    })?;
    for warning in &parsed.warnings {
        eprintln!("warning: {warning}");
    }
    let cfg = schema::validate(&parsed.root).map_err(|e| AppError::Config {
        message: format!("{} (at {})", e.message, e.path),
        path: Some(path.to_path_buf()),
        line: Some(e.line),
        column: Some(e.column),
    })?;
    // A builtin source without a name inside the file still needs a decision.
    let cfg = match cfg.logo.kind {
        LogoKind::Builtin(ref name) if name.is_empty() => {
            let mut cfg = cfg;
            cfg.logo.kind = LogoKind::Auto;
            let _ = ctx;
            cfg
        }
        _ => cfg,
    };
    Ok(cfg)
}

/// Commented example config written by `--gen-config`.
pub const EXAMPLE_CONFIG: &str = r#"// rustfetch example configuration (JSONC: comments and trailing commas allowed)
{
    "logo": {
        "type": "auto",              // auto | builtin | file | none
        "source": "arch",            // builtin name or path for "file"
        "color": { "1": "cyan", "2": "bright_cyan" }  // logo colour slots $1..$9
    },
    "display": {
        "separator": ": ",
        "color": { "keys": "blue", "title": "green" }
    },
    "modules": [
        "title", "separator", "os", "host", "kernel", "uptime",
        { "type": "cpu", "key": "Processor", "keyColor": "red", "format": "{name} ({cores})" },
        "memory", "break", "colors"
    ]
}
"#;
