//! rustfetch library: pipeline entry point.
//!
//! Flow: args -> config -> module list -> shared context -> detectors ->
//! typed results -> renderer (logo + lines) or JSON writer -> stdout.

#![deny(unsafe_code)]

pub mod cli;
pub mod config;
pub mod context;
pub mod error;
pub mod format;
pub mod logo;
pub mod modules;
pub mod render;
#[allow(unsafe_code)]
pub mod sys;
pub mod types;
pub mod util;

use cli::{Action, LogoOpt, OutputFormat};
use config::schema::LogoKind;
use context::Context;
use error::AppError;
use logo::{PreparedLogo, builtin, dynamic};
use render::layout::{RenderOptions, render_json, render_stat, render_text};
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

/// Where the logo comes from; CLI beats config beats autodetect.
#[derive(Debug)]
enum LogoChoice {
    Auto,
    Builtin(String),
    File(PathBuf),
    None,
}

/// Run the whole pipeline. Returns the process exit code:
/// 0 success, 1 config/runtime error, 2 invalid arguments.
pub fn run(args: &[OsString], stdout: &mut impl Write, stderr: &mut impl Write) -> i32 {
    match cli::parse(args) {
        Err(e) => {
            let _ = writeln!(stderr, "error: {e}");
            e.exit_code()
        }
        Ok(Action::Help) => {
            let _ = writeln!(stdout, "{}", cli::HELP);
            0
        }
        Ok(Action::Version) => {
            let _ = writeln!(stdout, "{}", cli::VERSION);
            0
        }
        Ok(Action::PrintStructure) => {
            let _ = writeln!(stdout, "{}", modules::DEFAULT_STRUCTURE.join(":"));
            0
        }
        Ok(Action::GenConfig(path)) => gen_config(path, stderr),
        Ok(Action::Run(opts)) => run_tool(&opts, stdout, stderr),
    }
}

fn gen_config(path: Option<PathBuf>, stderr: &mut impl Write) -> i32 {
    let target = match path {
        Some(p) => p,
        None => {
            let base = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .filter(|p| !p.as_os_str().is_empty())
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
            match base {
                Some(b) => b.join("rustfetch").join("config.jsonc"),
                None => {
                    let _ = writeln!(
                        stderr,
                        "error: no XDG_CONFIG_HOME or HOME; pass a path to --gen-config"
                    );
                    return 1;
                }
            }
        }
    };
    if target.exists() {
        let _ = writeln!(
            stderr,
            "error: refusing to overwrite existing file {}",
            target.display()
        );
        return 1;
    }
    if let Some(parent) = target.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match std::fs::write(&target, config::EXAMPLE_CONFIG) {
        Ok(_) => {
            let _ = writeln!(stderr, "config written to {}", target.display());
            0
        }
        Err(e) => {
            let _ = writeln!(stderr, "error: cannot write {}: {e}", target.display());
            1
        }
    }
}

fn run_tool(opts: &cli::CliOptions, stdout: &mut impl Write, stderr: &mut impl Write) -> i32 {
    // Fixture root override for tests (documented in AGENTS.md).
    let root = std::env::var_os("RUSTFETCH_TEST_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"));
    let mut ctx = Context::new(root);
    ctx.json_mode = opts.format == OutputFormat::Json;

    // Colour enablement: --pipe overrides NO_COLOR and tty detection.
    ctx.colors = match opts.pipe {
        Some(true) => false, // force pipe mode: plain output
        Some(false) => true, // force colours even when not a tty
        None => {
            let no_color = std::env::var("NO_COLOR")
                .map(|v| !v.is_empty())
                .unwrap_or(false);
            !no_color && sys::term::is_stdout_tty()
        }
    };

    // Config (errors -> exit 1).
    let cfg = match config::load(&ctx, &opts.config) {
        Ok(c) => c,
        Err(e) => {
            let _ = writeln!(stderr, "error: {e}");
            return e.exit_code();
        }
    };

    // Logo decision: CLI > config > autodetect.
    let logo_choice: Result<LogoChoice, AppError> = match &opts.logo {
        LogoOpt::None => Ok(LogoChoice::None),
        LogoOpt::Auto => match &cfg.logo.kind {
            LogoKind::None => Ok(LogoChoice::None),
            LogoKind::Auto => Ok(LogoChoice::Auto),
            LogoKind::Builtin(name) => Ok(LogoChoice::Builtin(name.clone())),
            LogoKind::File(p) => Ok(LogoChoice::File(p.clone())),
        },
        LogoOpt::Name(name) => Ok(LogoChoice::Builtin(name.clone())),
        LogoOpt::Path(p) => Ok(LogoChoice::File(p.clone())),
    };
    let logo_choice = match logo_choice {
        Ok(c) => c,
        Err(e) => {
            let _ = writeln!(stderr, "error: {e}");
            return e.exit_code();
        }
    };

    // Build the selected module list.
    let mut selected: Vec<(&'static modules::ModuleDef, modules::ModuleOptions)> = Vec::new();
    if let Some(structure) = &opts.structure {
        for name in structure {
            match modules::find(name) {
                Some(def) => selected.push((def, modules::ModuleOptions::default())),
                None => {
                    let known: Vec<&str> = modules::MODULES.iter().map(|m| m.name).collect();
                    let _ = writeln!(
                        stderr,
                        "error: unknown module '{name}' in --structure (known: {})",
                        known.join(", ")
                    );
                    return 2;
                }
            }
        }
    } else if !cfg.modules.is_empty() {
        for module_cfg in &cfg.modules {
            match modules::find(&module_cfg.kind) {
                Some(def) => selected.push((
                    def,
                    modules::ModuleOptions {
                        key: module_cfg.key.clone(),
                        key_color: module_cfg.key_color,
                        format: module_cfg.format.clone(),
                    },
                )),
                None => {
                    let _ = writeln!(
                        stderr,
                        "error: unknown module '{}' in config modules",
                        module_cfg.kind
                    );
                    return 1;
                }
            }
        }
    } else {
        for name in modules::DEFAULT_STRUCTURE {
            if let Some(def) = modules::find(name) {
                selected.push((def, modules::ModuleOptions::default()));
            }
        }
    }

    // Run detectors.
    let outcomes = modules::run_modules(&selected, &ctx);

    // Output.
    let code = match opts.format {
        OutputFormat::Json => match write_all(stdout, |out| render_json(&outcomes, out)) {
            Ok(()) => 0,
            Err(e) => broken_or_error(e),
        },
        OutputFormat::Text => {
            // Resolve builtin logo (for art + palette).
            let builtin_def: Option<&'static builtin::BuiltinLogo> = match &logo_choice {
                LogoChoice::None => None,
                LogoChoice::Builtin(name) => match builtin::find(name) {
                    Some(l) => Some(l),
                    None => {
                        let known: Vec<&str> = builtin::LOGOS.iter().map(|l| l.name).collect();
                        let _ = writeln!(
                            stderr,
                            "error: unknown builtin logo '{name}' (known: {})",
                            known.join(", ")
                        );
                        return 2;
                    }
                },
                LogoChoice::Auto => Some(builtin::detect(&ctx)),
                LogoChoice::File(_) => None,
            };
            let prepared = match (&logo_choice, builtin_def) {
                (LogoChoice::File(path), _) => match logo::builtin::load_user_logo(path) {
                    Ok(lines) => PreparedLogo::from_lines(lines),
                    Err(e) => {
                        let _ = writeln!(stderr, "error: cannot load logo {}: {e}", path.display());
                        return 1;
                    }
                },
                (_, Some(logo)) => {
                    let art = dynamic::resolve_art(logo.art, logo.name);
                    PreparedLogo::from_lines(art.lines().map(String::from).collect())
                }
                _ => PreparedLogo::none(),
            };
            let palette: [&str; 9] = builtin_def.map(|l| l.palette).unwrap_or(GENERIC_PALETTE);
            let logo_colors = prepared.colorize(&palette, &cfg.logo.colors, ctx.colors);

            let ropts = RenderOptions {
                colors: ctx.colors,
                separator: cfg.display.separator.clone(),
                key_color: cfg.display.key_color,
                title_color: cfg.display.title_color,
                width: sys::term::terminal_width(),
            };
            match write_all(stdout, |out| {
                render_text(&outcomes, &prepared, &logo_colors, &ropts, out)
            }) {
                Ok(()) => 0,
                Err(e) => broken_or_error(e),
            }
        }
    };

    // --stat goes to stderr after the main output.
    if opts.stat {
        let _ = write_all(stderr, |out| render_stat(&outcomes, out));
    }
    code
}

const GENERIC_PALETTE: [&str; 9] = [
    "bright_green",
    "green",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
];

fn write_all(
    out: &mut impl Write,
    f: impl FnOnce(&mut dyn Write) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let mut sink = Sink { out, broken: None };
    let _ = f(&mut sink);
    match sink.broken {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

struct Sink<'a> {
    out: &'a mut (dyn Write + 'a),
    broken: Option<std::io::Error>,
}

impl Write for Sink<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self.out.write(buf) {
            Ok(n) => Ok(n),
            Err(e) => {
                if self.broken.is_none() {
                    self.broken = Some(e);
                }
                Ok(buf.len()) // swallow and continue so output assembly completes
            }
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.out.flush()
    }
}

fn broken_or_error(e: std::io::Error) -> i32 {
    if e.kind() == std::io::ErrorKind::BrokenPipe {
        0 // SIGPIPE-style success (rustfetch | head -1)
    } else {
        eprintln!("error: write failed: {e}");
        1
    }
}
