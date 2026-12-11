//! statx(2) wrapper: file birth time (used by the disk module).

/// Birth time of `path` in milliseconds since the epoch, when the kernel
/// and filesystem support STATX_BTIME; `None` otherwise.
pub fn birth_time_ms(path: &std::path::Path) -> Option<u64> {
    let name = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).ok()?;
    // SAFETY: `stx` is a valid statx output buffer; `name` is a
    // NUL-terminated path string valid for the duration of the call.
    let mut stx: libc::statx = unsafe { std::mem::zeroed() };
    // SAFETY: see above; SYS_statx is the statx syscall number from libc.
    let rc = unsafe {
        libc::syscall(
            libc::SYS_statx,
            0, // dirfd: absolute path
            name.as_ptr(),
            0, // flags
            libc::STATX_BTIME,
            &mut stx as *mut libc::statx,
        )
    };
    if rc != 0 {
        return None;
    }
    // Mask reports which fields are filled; btime must be present.
    if stx.stx_mask & libc::STATX_BTIME == 0 {
        return None;
    }
    let btime = &stx.stx_btime;
    if btime.tv_sec <= 685065600 {
        // Birth of Linux guard, matching upstream.
        return None;
    }
    Some(btime.tv_sec as u64 * 1000 + btime.tv_nsec as u64 / 1_000_000)
}
