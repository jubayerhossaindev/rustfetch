//! Strip terminal escape sequences and control characters from untrusted
//! text before it reaches stdout. Applied to every detected string.

/// Remove ANSI escape sequences (CSI, OSC, other two-char ESC forms),
/// C0/C1 control characters and DEL. Input is expected to be a single
/// logical line; newlines are stripped as well.
pub fn sanitize_line(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => {
                match chars.peek() {
                    Some('[') => {
                        chars.next();
                        // CSI: ESC [ params final-byte(0x40..=0x7e)
                        while let Some(&n) = chars.peek() {
                            chars.next();
                            if ('\x40'..='\x7e').contains(&n) {
                                break;
                            }
                        }
                    }
                    Some(']') => {
                        chars.next();
                        // OSC: terminated by BEL or ESC \
                        while let Some(n) = chars.next() {
                            if n == '\x07' {
                                break;
                            }
                            if n == '\x1b' {
                                if chars.peek() == Some(&'\\') {
                                    chars.next();
                                }
                                break;
                            }
                        }
                    }
                    Some(_) => {
                        // Two-character escape such as ESC ( B
                        chars.next();
                    }
                    None => {}
                }
            }
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Trim a sysfs/procfs value: trailing newlines, NULs, spaces; strip escapes.
pub fn clean_value(s: &str) -> String {
    sanitize_line(s.trim_matches(['\n', '\r', '\0', ' ']).trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_csi_osc_and_controls() {
        assert_eq!(sanitize_line("\x1b[31mEvil\x1b[0m"), "Evil");
        assert_eq!(sanitize_line("\x1b]0;title\x07ok"), "ok");
        assert_eq!(sanitize_line("\x1b]8;;http://x\x1b\\ok"), "ok");
        assert_eq!(sanitize_line("a\x07b\u{9b}31mc"), "ab31mc");
        assert_eq!(sanitize_line("plain"), "plain");
    }

    #[test]
    fn clean_value_trims() {
        assert_eq!(clean_value("model\n"), "model");
        assert_eq!(clean_value("arm\0"), "arm");
        assert_eq!(clean_value("\x1b[3mx\x1b[0m"), "x");
    }
}
