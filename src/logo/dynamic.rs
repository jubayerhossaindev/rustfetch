//! Dynamic logo loading: reads ASCII logo art from data directories at
//! runtime instead of embedding at compile time. Falls back to the embedded
//! `art` field when no data file is found.

use std::path::PathBuf;

/// Candidate directories (in priority order) for logo data files.
pub fn logo_data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    // XDG_DATA_HOME/rustfetch/logos  (e.g. ~/.local/share/rustfetch/logos)
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            dirs.push(PathBuf::from(xdg).join("rustfetch").join("logos"));
        }
    }

    // ~/.local/share/rustfetch/logos
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            dirs.push(PathBuf::from(home).join(".local/share/rustfetch/logos"));
        }
    }

    // System-wide
    dirs.push(PathBuf::from("/usr/share/rustfetch/logos"));

    // Beside the binary (useful for portable/AppImage installs)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("share/rustfetch/logos"));
            dirs.push(parent.join("logos"));
        }
    }

    dirs
}

/// Load logo art for `name` from a data directory file `<name>.txt`.
/// Returns `None` when no data file is found anywhere.
pub fn load_dynamic_art(name: &str) -> Option<String> {
    let filename = format!("{name}.txt");
    for dir in logo_data_dirs() {
        let path = dir.join(&filename);
        if path.is_file() {
            return std::fs::read_to_string(&path).ok();
        }
    }
    None
}

/// Resolve the art for a builtin logo: dynamic file first, embedded fallback.
pub fn resolve_art(embedded: &'static str, name: &str) -> String {
    load_dynamic_art(name).unwrap_or_else(|| embedded.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_data_dirs_returns_entries() {
        let dirs = logo_data_dirs();
        assert!(!dirs.is_empty());
        assert!(
            dirs.iter()
                .any(|d| d.as_os_str() == "/usr/share/rustfetch/logos")
        );
    }
}
