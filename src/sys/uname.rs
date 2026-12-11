//! `uname(2)` wrapper.

use std::ffi::CStr;

#[derive(Clone, Debug)]
pub struct UnameInfo {
    pub sysname: String,
    pub nodename: String,
    pub release: String,
    pub version: String,
    pub machine: String,
}

/// Reads kernel identity via `uname(2)`.
pub fn uname() -> std::io::Result<UnameInfo> {
    // SAFETY: `uts` is a fully initialized, thread-local `utsname` buffer;
    // uname(2) only writes into it and returns 0 on success.
    let mut uts: libc::utsname = unsafe { std::mem::zeroed() };
    // SAFETY: pointer to the buffer above, valid for the call duration.
    let rc = unsafe { libc::uname(&mut uts) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(UnameInfo {
        sysname: cstr_field(&uts.sysname),
        nodename: cstr_field(&uts.nodename),
        release: cstr_field(&uts.release),
        version: cstr_field(&uts.version),
        machine: cstr_field(&uts.machine),
    })
}

/// SAFETY: `field` is a NUL-terminated array written by uname(2).
fn cstr_field(field: &[libc::c_char]) -> String {
    // SAFETY: see above; the buffer is NUL-terminated by the kernel.
    unsafe {
        CStr::from_ptr(field.as_ptr())
            .to_string_lossy()
            .into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uname_reports_kernel() {
        let info = uname().unwrap();
        assert_eq!(info.sysname, "Linux");
        assert!(!info.release.is_empty());
    }
}
