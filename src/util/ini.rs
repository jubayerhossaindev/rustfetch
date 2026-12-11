//! Minimal INI parser for GTK/KDE settings files.

/// Parsed key/value pairs keyed by lowercased (section, key).
#[derive(Debug, Default)]
pub struct Ini {
    entries: Vec<(String, String, String)>,
}

impl Ini {
    pub fn parse(text: &str) -> Ini {
        let mut section = String::new();
        let mut out = Vec::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_lowercase();
                continue;
            }
            let (k, v) = match line.split_once('=') {
                Some((k, v)) => (k, v),
                None => match line.split_once(':') {
                    Some((k, v)) => (k, v),
                    None => continue,
                },
            };
            let key = k.trim().to_lowercase();
            let value = v.trim().trim_matches('"').trim_matches('\'').to_string();
            if !key.is_empty() {
                out.push((section.clone(), key, value));
            }
        }
        Ini { entries: out }
    }

    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        let (s, k) = (section.to_lowercase(), key.to_lowercase());
        self.entries
            .iter()
            .find(|(sec, key, _)| *sec == s && *key == k)
            .map(|(_, _, v)| v.as_str())
    }

    pub fn get_any_section(&self, key: &str) -> Option<&str> {
        let k = key.to_lowercase();
        self.entries
            .iter()
            .find(|(_, key, _)| *key == k)
            .map(|(_, _, v)| v.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_and_quotes() {
        let ini = Ini::parse(
            "[Settings]\ngtk-theme-name=\"Adwaita\"\n; comment\n\n[Icons]\nTheme = Papirus\n",
        );
        assert_eq!(ini.get("Settings", "gtk-theme-name"), Some("Adwaita"));
        assert_eq!(ini.get("icons", "theme"), Some("Papirus"));
        assert_eq!(ini.get("Settings", "missing"), None);
    }
}
