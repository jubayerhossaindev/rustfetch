//! Terminal detection: isatty + window size via ioctl.

pub fn is_stdout_tty() -> bool {
    // SAFETY: isatty(3) only inspects fd 1.
    unsafe { libc::isatty(1) == 1 }
}

/// Current terminal width in columns, if stdout is a terminal.
pub fn terminal_width() -> Option<usize> {
    // SAFETY: `ws` is a valid winsize buffer; TIOCGWINSZ writes into it.
    let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
    // SAFETY: see above.
    let rc = unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut ws) };
    if rc == 0 && ws.ws_col > 0 {
        Some(ws.ws_col as usize)
    } else {
        None
    }
}
