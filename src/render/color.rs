//! Colour model: 16 ANSI names plus hex; rendering to escape sequences.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    /// ANSI 0..=15 (0-7 normal, 8-15 bright).
    Idx(u8),
    Rgb(u8, u8, u8),
}

pub const DEFAULT_KEY_COLOR: Color = Color::Idx(4); // blue
pub const DEFAULT_TITLE_COLOR: Color = Color::Idx(2); // green
pub const RESET: &str = "\x1b[0m";

const NAMES: &[(&str, u8)] = &[
    ("black", 0),
    ("red", 1),
    ("green", 2),
    ("yellow", 3),
    ("blue", 4),
    ("magenta", 5),
    ("cyan", 6),
    ("white", 7),
    ("bright_black", 8),
    ("bright_red", 9),
    ("bright_green", 10),
    ("bright_yellow", 11),
    ("bright_blue", 12),
    ("bright_magenta", 13),
    ("bright_cyan", 14),
    ("bright_white", 15),
];

impl Color {
    pub fn parse(s: &str) -> Option<Color> {
        let s = s.trim();
        let lower = s.to_lowercase().replace(['-', ' '], "_");
        if let Some((_, idx)) = NAMES.iter().find(|(n, _)| *n == lower) {
            return Some(Color::Idx(*idx));
        }
        if s == "none" || s.is_empty() {
            return None;
        }
        let hex = s.strip_prefix('#').unwrap_or(s);
        if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some(Color::Rgb(r, g, b));
        }
        None
    }

    /// ANSI SGR foreground prefix; empty string when colours are off.
    pub fn fg(self, enabled: bool) -> String {
        if !enabled {
            return String::new();
        }
        match self {
            Color::Idx(n) if n < 8 => format!("\x1b[{}m", 30 + n),
            Color::Idx(n) => format!("\x1b[{}m", 90 + n - 8),
            Color::Rgb(r, g, b) => format!("\x1b[38;2;{r};{g};{b}m"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_named_and_hex() {
        assert_eq!(Color::parse("Blue"), Some(Color::Idx(4)));
        assert_eq!(Color::parse("bright-cyan"), Some(Color::Idx(14)));
        assert_eq!(Color::parse("#ff0000"), Some(Color::Rgb(255, 0, 0)));
        assert_eq!(Color::parse("bogus"), None);
    }

    #[test]
    fn fg_codes() {
        assert_eq!(Color::Idx(1).fg(true), "\x1b[31m");
        assert_eq!(Color::Idx(9).fg(true), "\x1b[91m");
        assert_eq!(Color::Rgb(1, 2, 3).fg(true), "\x1b[38;2;1;2;3m");
        assert_eq!(Color::Idx(1).fg(false), "");
    }
}
