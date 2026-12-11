//! `gethostname(2)` wrapper.

/// Returns the (possibly long) hostname, empty string on failure.
pub fn get_hostname() -> String {
    let mut buf = vec![0u8; 256];
    // SAFETY: `buf` is a valid 256 byte buffer and the length is passed to
    // gethostname(2), which NUL-terminates within the bound on success.
    let rc = unsafe { libc::gethostname(buf.as_mut_ptr() as *mut libc::c_char, buf.len()) };
    if rc != 0 {
        return String::new();
    }
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn hostname_is_printable() {
        let h = super::get_hostname();
        assert!(h.chars().all(|c| !c.is_control()));
    }
}
