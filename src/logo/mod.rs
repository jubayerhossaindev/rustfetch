//! Logo layer: builtin artwork, user files, colour slot expansion.

pub mod builtin;
pub mod dynamic;

use crate::render::color::Color;
use crate::render::width::display_width;

#[derive(Debug, Clone)]
pub struct PreparedLogo {
    pub lines: Vec<String>,
    pub width: usize,
}

impl PreparedLogo {
    pub fn from_lines(lines: Vec<String>) -> PreparedLogo {
        let width = lines.iter().map(|l| display_width(l)).max().unwrap_or(0);
        PreparedLogo { lines, width }
    }

    pub fn none() -> PreparedLogo {
        PreparedLogo {
            lines: Vec::new(),
            width: 0,
        }
    }

    /// Expand `$1..$9` colour slots and `$$` into final ANSI lines.
    pub fn colorize(
        &self,
        palette: &[&str; 9],
        slot_overrides: &[(u8, Color)],
        enabled: bool,
    ) -> Vec<String> {
        let colors: Vec<Option<Color>> = (1..=9)
            .map(|slot| {
                if let Some((_, c)) = slot_overrides.iter().find(|(s, _)| *s == slot) {
                    Some(*c)
                } else {
                    Color::parse(palette[(slot - 1) as usize])
                }
            })
            .collect();
        self.lines
            .iter()
            .map(|line| {
                let mut out = String::new();
                let mut colored = false;
                let mut chars = line.chars().peekable();
                while let Some(c) = chars.next() {
                    if c == '$' {
                        match chars.peek() {
                            Some(d @ '1'..='9') => {
                                let slot = *d as u8 - b'0';
                                chars.next();
                                if let Some(color) = colors[(slot - 1) as usize] {
                                    if enabled {
                                        out.push_str(&color.fg(true));
                                        colored = true;
                                    }
                                }
                            }
                            Some('$') => {
                                chars.next();
                                out.push('$');
                            }
                            _ => out.push('$'),
                        }
                    } else {
                        out.push(c);
                    }
                }
                if colored {
                    out.push_str(crate::render::color::RESET);
                }
                out
            })
            .collect()
    }
}
