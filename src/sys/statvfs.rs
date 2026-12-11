//! `statvfs(3)` wrapper: total/available bytes and inode counts.

/// `(total_bytes, avail_bytes, files_total, files_free)` via statvfs(3).
/// Uses `f_bavail`/`f_favail` (available to unprivileged users).
pub fn disk_usage(path: &std::path::Path) -> std::io::Result<(u64, u64, u64, u64)> {
    let name = std::ffi::CString::new(path.as_os_str().as_encoded_bytes())
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "path contains NUL"))?;
    // SAFETY: `st` is a valid statvfs output buffer; `name` is a
    // NUL-terminated path string valid for the duration of the call.
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: see above.
    let rc = unsafe { libc::statvfs(name.as_ptr(), &mut st) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let unit = if st.f_frsize > 0 {
        st.f_frsize
    } else {
        st.f_bsize
    } as u64;
    Ok((
        st.f_blocks as u64 * unit,
        st.f_bavail as u64 * unit,
        st.f_files as u64,
        st.f_favail as u64,
    ))
}
