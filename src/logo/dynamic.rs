//! Dynamic logo loading from user and system data directories.
//!
//! Supports legacy flat files as well as the vendored letter-directory tree.
//! Every loaded file uses the same size cap and terminal-control sanitization
//! as an explicitly supplied user logo.

use std::path::{Path, PathBuf};

/// Candidate directories (in priority order) for logo data files.
pub fn logo_data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    // XDG_DATA_HOME/rustfetch/logos (e.g. ~/.local/share/rustfetch/logos).
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            dirs.push(PathBuf::from(xdg).join("rustfetch").join("logos"));
        }
    }

    // ~/.local/share/rustfetch/logos.
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            dirs.push(PathBuf::from(home).join(".local/share/rustfetch/logos"));
        }
    }

    // System-wide locations used by Linux distributions and local installs.
    dirs.push(PathBuf::from("/usr/local/share/rustfetch/logos"));
    dirs.push(PathBuf::from("/usr/share/rustfetch/logos"));

    // Relative to the installation prefix (e.g. AppDir/usr/share).
    if let Ok(exe) = std::env::current_exe() {
        if let Some(directory) = binary_prefix_logo_dir(&exe) {
            dirs.push(directory);
        }
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("share/rustfetch/logos"));
            dirs.push(parent.join("logos"));
        }
    }

    dirs
}

/// Resolve share/rustfetch/logos from an executable installed as PREFIX/bin/name.
fn binary_prefix_logo_dir(executable: &Path) -> Option<PathBuf> {
    executable
        .parent()?
        .parent()
        .map(|prefix| prefix.join("share").join("rustfetch").join("logos"))
}

/// Resolve the legacy flat path first, then the upstream Fastfetch
/// letter-directory layout. The generic fallback artwork is stored under
/// underscore/unknown.txt upstream.
fn candidate_paths(directory: &Path, name: &str) -> Vec<PathBuf> {
    let filename = format!("{name}.txt");
    let mut paths = vec![directory.join(&filename)];

    if name == "generic" {
        paths.push(directory.join("_").join("unknown.txt"));
    }

    if let Some(first) = name.chars().next() {
        if first.is_ascii_alphanumeric() {
            paths.push(
                directory
                    .join(first.to_ascii_lowercase().to_string())
                    .join(&filename),
            );
        }
    }

    paths
}

/// Load logo art from one of the configured directories.
/// File size is capped and terminal control sequences are sanitized.
pub fn load_dynamic_art(name: &str) -> Option<String> {
    load_dynamic_art_from_dirs(name, &logo_data_dirs())
}

fn load_dynamic_art_from_dirs(name: &str, directories: &[PathBuf]) -> Option<String> {
    for directory in directories {
        for path in candidate_paths(directory, name) {
            if path.is_file() {
                return crate::logo::builtin::load_user_logo(&path)
                    .ok()
                    .map(|lines| lines.join("\n"));
            }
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
        assert!(
            dirs.iter()
                .any(|d| d.as_os_str() == "/usr/local/share/rustfetch/logos")
        );
    }

    #[test]
    fn appimage_prefix_resolves_bundled_logo_directory() {
        let executable = Path::new("/opt/rustfetch.AppDir/usr/bin/rustfetch");
        assert_eq!(
            binary_prefix_logo_dir(executable),
            Some(PathBuf::from(
                "/opt/rustfetch.AppDir/usr/share/rustfetch/logos"
            ))
        );
    }

    #[test]
    fn nested_upstream_logo_path_is_resolved_and_sanitized() {
        let root =
            std::env::temp_dir().join(format!("rustfetch-dynamic-logo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let nested = root.join("m");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("manjaro.txt"), "\x1b[31mmanjaro\x1b[0m\n").unwrap();

        let loaded = load_dynamic_art_from_dirs("manjaro", std::slice::from_ref(&root));
        assert_eq!(loaded.as_deref(), Some("manjaro"));

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn legacy_flat_logo_file_remains_supported() {
        let root = std::env::temp_dir().join(format!(
            "rustfetch-dynamic-flat-logo-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("arch.txt"), "arch\n").unwrap();

        let loaded = load_dynamic_art_from_dirs("arch", std::slice::from_ref(&root));
        assert_eq!(loaded.as_deref(), Some("arch"));

        std::fs::remove_dir_all(root).unwrap();
    }
}
