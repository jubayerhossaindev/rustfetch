//! `wm`: same-uid process scan against a known WM list, plus session
//! type suffix (Wayland/X11) from XDG_SESSION_TYPE.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::sys::passwd;
use crate::types::{Entry, ModuleError, Value};
use crate::util::process::list_same_uid_processes;
use crate::util::sanitize::sanitize_line;

const WMS: &[&str] = &[
    "mutter",
    "gnome-shell",
    "kwin_wayland",
    "kwin_x11",
    "kwin",
    "weston",
    "sway",
    "i3",
    "hyprland",
    "labwc",
    "river",
    "wayfire",
    "openbox",
    "blackbox",
    "fluxbox",
    "xfwm4",
    "marco",
    "muffin",
    "compiz",
    "herbstluftwm",
    "bspwm",
    "dwm",
    "awesome",
    "enlightenment",
    "icewm",
    "jwm",
    "metacity",
    "sawfish",
    "xmonad",
    "cwm",
    "2bwm",
    "dwl",
    "niri",
    "cosmic-comp",
    "labb",
    "treewm",
];

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let euid = passwd::current_uid();
    let procs = list_same_uid_processes(ctx, euid);
    let mut wm: Option<String> = None;
    for (_, name) in procs {
        if WMS.contains(&name.as_str()) {
            wm = Some(name);
            break;
        }
    }
    let wm =
        wm.ok_or_else(|| ModuleError::NotAvailable("no window manager process found".to_string()))?;
    let wm = sanitize_line(&wm);
    let session = ctx.env_str("XDG_SESSION_TYPE").map(|s| s.to_lowercase());
    let text = match session.as_deref() {
        Some("wayland") => format!("{wm} (Wayland)"),
        Some("x11") | Some("tty") => format!("{wm} (X11)"),
        _ => wm.clone(),
    };
    Ok(vec![Entry::new(text).field("name", Value::Str(wm)).field(
        "wayland",
        Value::Bool(session.as_deref() == Some("wayland")),
    )])
}
