//! Module registry and scheduler.
//!
//! Rules (enforced by review): detectors return typed data and never print;
//! modules never touch the renderer; all filesystem reads go through
//! `Context`; all unsafe lives in `src/sys`.

pub mod battery;
pub mod break_line;
pub mod colors;
pub mod cpu;
pub mod cursor;
pub mod de;
pub mod disk;
pub mod display;
pub mod font;
pub mod gpu;
pub mod gtk;
pub mod host;
pub mod icons;
pub mod kernel;
pub mod locale;
pub mod localip;
pub mod memory;
pub mod os;
pub mod packages;
pub mod poweradapter;
pub mod separator;
pub mod shell;
pub mod swap;
pub mod terminal;
pub mod terminalfont;
pub mod theme;
pub mod title;
pub mod uptime;
pub mod wm;
pub mod wmtheme;

use crate::context::Context;
use crate::render::color::Color;
use crate::types::{Entry, ModuleError};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub type Detect = fn(&Context, &ModuleOptions) -> Result<Vec<Entry>, ModuleError>;

pub struct ModuleDef {
    /// CLI/config name, lowercase (e.g. `os`).
    pub name: &'static str,
    /// JSON output `"type"` value (upstream display name).
    pub json_type: &'static str,
    /// Default rendered key.
    pub default_key: &'static str,
    /// Slow modules run on worker threads with a deadline.
    pub slow: bool,
    /// JSON result is always a list (upstream multi-entry modules).
    pub json_list: bool,
    pub detect: Detect,
}

/// Per-module overrides coming from the CLI or config.
#[derive(Clone, Debug, Default)]
pub struct ModuleOptions {
    pub key: Option<String>,
    pub key_color: Option<Color>,
    pub format: Option<String>,
}

pub struct ModuleOutcome {
    pub def: &'static ModuleDef,
    pub options: ModuleOptions,
    pub result: Result<Vec<Entry>, ModuleError>,
    pub duration_us: u64,
}

macro_rules! def {
    ($name:literal, $json:literal, $key:literal, $slow:literal, $list:literal, $module:ident) => {
        ModuleDef {
            name: $name,
            json_type: $json,
            default_key: $key,
            slow: $slow,
            json_list: $list,
            detect: $module::detect,
        }
    };
}

pub static MODULES: &[ModuleDef] = &[
    def!("title", "Title", "", false, false, title),
    def!("separator", "Separator", "", false, false, separator),
    def!("os", "OS", "OS", false, false, os),
    def!("host", "Host", "Host", false, false, host),
    def!("kernel", "Kernel", "Kernel", false, false, kernel),
    def!("uptime", "Uptime", "Uptime", false, false, uptime),
    def!("packages", "Packages", "Packages", true, false, packages),
    def!("shell", "Shell", "Shell", true, false, shell),
    def!("display", "Display", "Display", false, false, display),
    def!("de", "DE", "DE", false, false, de),
    def!("wm", "WM", "WM", false, false, wm),
    def!("wmtheme", "WMTheme", "WM Theme", false, false, wmtheme),
    def!("theme", "Theme", "Theme", false, false, theme),
    def!("icons", "Icons", "Icons", false, false, icons),
    def!("font", "Font", "Font", false, false, font),
    def!("cursor", "Cursor", "Cursor", false, false, cursor),
    def!("terminal", "Terminal", "Terminal", false, false, terminal),
    def!(
        "terminalfont",
        "TerminalFont",
        "Terminal Font",
        false,
        false,
        terminalfont
    ),
    def!("cpu", "CPU", "CPU", false, false, cpu),
    def!("gpu", "GPU", "GPU", false, true, gpu),
    def!("memory", "Memory", "Memory", false, false, memory),
    def!("swap", "Swap", "Swap", false, false, swap),
    def!("disk", "Disk", "Disk", true, true, disk),
    def!("localip", "LocalIp", "Local IP", false, true, localip),
    def!("battery", "Battery", "Battery", false, true, battery),
    def!(
        "poweradapter",
        "PowerAdapter",
        "Power Adapter",
        false,
        false,
        poweradapter
    ),
    def!("locale", "Locale", "Locale", false, false, locale),
    def!("break", "Break", "", false, false, break_line),
    def!("colors", "Colors", "", false, false, colors),
];

pub fn find(name: &str) -> Option<&'static ModuleDef> {
    MODULES.iter().find(|m| m.name == name)
}

/// Default structure, ordered exactly like upstream defaultOrder for the
/// modules rustfetch implements (verified against tag 2.72.0).
pub const DEFAULT_STRUCTURE: &[&str] = &[
    "title",
    "separator",
    "os",
    "host",
    "kernel",
    "uptime",
    "packages",
    "shell",
    "display",
    "de",
    "wm",
    "wmtheme",
    "theme",
    "icons",
    "font",
    "cursor",
    "terminal",
    "terminalfont",
    "cpu",
    "gpu",
    "memory",
    "swap",
    "disk",
    "localip",
    "battery",
    "poweradapter",
    "locale",
    "break",
    "colors",
];

/// Run selected modules: slow ones start on worker threads first, fast
/// ones run inline in order, slow results are joined with a deadline.
/// Every detector is wrapped in `catch_unwind` (NFR-01).
pub fn run_modules(
    selected: &[(&'static ModuleDef, ModuleOptions)],
    ctx: &Context,
) -> Vec<ModuleOutcome> {
    const SLOW_LIMIT: Duration = Duration::from_secs(4);
    let mut handles = Vec::new();
    for (idx, (def, opts)) in selected.iter().enumerate() {
        if def.slow {
            let ctx2 = ctx.clone();
            let def2: &'static ModuleDef = def;
            let opts2 = opts.clone();
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(detect_run(&ctx2, def2, &opts2));
            });
            handles.push((idx, rx));
        }
    }

    let mut outcomes: Vec<Option<ModuleOutcome>> = (0..selected.len()).map(|_| None).collect();
    for (idx, (def, opts)) in selected.iter().enumerate() {
        if !def.slow {
            outcomes[idx] = Some(detect_run(ctx, def, opts));
        }
    }
    for (idx, rx) in handles {
        let (def, opts) = &selected[idx];
        outcomes[idx] = Some(match rx.recv_timeout(SLOW_LIMIT) {
            Ok(o) => o,
            Err(_) => ModuleOutcome {
                def,
                options: opts.clone(),
                result: Err(ModuleError::Timeout),
                duration_us: SLOW_LIMIT.as_micros() as u64,
            },
        });
    }
    outcomes.into_iter().flatten().collect()
}

fn detect_run(ctx: &Context, def: &'static ModuleDef, opts: &ModuleOptions) -> ModuleOutcome {
    let start = Instant::now();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (def.detect)(ctx, opts)))
        .unwrap_or_else(|payload| {
            let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else {
                "panic".to_string()
            };
            Err(ModuleError::Unsupported(format!("module panicked: {msg}")))
        });
    ModuleOutcome {
        def,
        options: opts.clone(),
        result,
        duration_us: start.elapsed().as_micros() as u64,
    }
}
