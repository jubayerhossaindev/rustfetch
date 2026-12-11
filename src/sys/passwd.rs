//! `getpwuid_r` wrapper: user name and login shell for the current euid.

pub fn current_uid() -> u32 {
    // SAFETY: geteuid(2) takes no arguments and cannot fail.
    unsafe { libc::geteuid() }
}

pub struct PasswdEntry {
    pub name: String,
    pub shell: String,
    /// GECOS full name (before the first comma).
    pub full_name: String,
}

/// passwd database entry for `uid`, or `None` when the uid has no entry
/// (common inside containers).
pub fn passwd_entry(uid: u32) -> Option<PasswdEntry> {
    // SAFETY: `pwd` is zero-initialized as the output struct, `buf` backs the
    // string members, and `result` reports whether an entry was found. All
    // pointers passed are valid for the duration of the call and string
    // fields are copied out while `buf` is still alive.
    let mut pwd: libc::passwd = unsafe { std::mem::zeroed() };
    let mut buf = vec![0u8; 4096];
    let mut result: *mut libc::passwd = std::ptr::null_mut();
    // SAFETY: see above.
    let rc = unsafe {
        libc::getpwuid_r(
            uid,
            &mut pwd,
            buf.as_mut_ptr() as *mut libc::c_char,
            buf.len(),
            &mut result,
        )
    };
    if rc != 0 || result.is_null() {
        return None;
    }
    let name = unsafe { c_field(pwd.pw_name) };
    let shell = unsafe { c_field(pwd.pw_shell) };
    let gecos = unsafe { c_field(pwd.pw_gecos) };
    Some(PasswdEntry {
        name,
        shell,
        full_name: gecos.split(',').next().unwrap_or("").to_string(),
    })
}

/// SAFETY: `p` points inside `buf` above, still alive; NUL-terminated.
unsafe fn c_field(p: *const libc::c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        // SAFETY: pointer validity established by passwd_entry.
        unsafe { std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_current_uid() {
        // In a container without /etc/passwd the entry may be missing; the
        // contract is only "no panic, sane shell or empty".
        if let Some(entry) = passwd_entry(current_uid()) {
            assert!(!entry.name.is_empty());
        }
    }
}
