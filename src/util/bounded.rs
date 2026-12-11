//! Bounded file reads. Untrusted input never grows past its limit.

use std::fs;
use std::io::Read;
use std::path::Path;

/// Read at most `max` bytes from `path`.
///
/// Symlinks are followed (via `fs::metadata`) but non-regular files
/// (FIFOs, devices, sockets, directories) are refused before opening so
/// we can never block on a pipe. Returns [`TooLarge`](io::ErrorKind::InvalidData)
/// style errors when the file exceeds the limit.
pub fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>, std::io::Error> {
    let meta = fs::metadata(path)?;
    if !meta.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("{} is not a regular file", path.display()),
        ));
    }
    let file = fs::File::open(path)?;
    let mut buf = Vec::new();
    file.take(max + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > max {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{} exceeds the {} byte limit", path.display(), max),
        ));
    }
    Ok(buf)
}

/// [`read_bounded`] with lossy UTF-8 conversion; NUL and non-UTF-8 bytes
/// are replaced instead of failing.
pub fn read_bounded_lossy(path: &Path, max: u64) -> Result<String, std::io::Error> {
    let bytes = read_bounded(path, max)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// First `max` bytes trimmed of trailing whitespace/NUL, as lossy text.
pub fn read_trimmed(path: &Path, max: u64) -> Result<String, std::io::Error> {
    let text = read_bounded_lossy(path, max)?;
    Ok(text.trim_end_matches(['\n', '\r', '\0', ' ']).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    #[allow(unsafe_code)]
    fn refuses_fifo_without_blocking() {
        let dir = std::env::temp_dir().join(format!("rustfetch-bounded-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let fifo = dir.join("pipe");
        let rc = unsafe {
            libc::mkfifo(
                fifo.as_os_str().as_encoded_bytes().as_ptr() as *const libc::c_char,
                0o644,
            )
        };
        if rc != 0 {
            // Sandbox without mkfifo support: skip rather than hang.
            return;
        }
        // Must fail fast, not block forever on open().
        let res = read_bounded(&fifo, 1024);
        fs::remove_file(&fifo).ok();
        assert!(res.is_err(), "FIFO read must be refused");
    }

    #[test]
    fn enforces_size_limit() {
        let dir = std::env::temp_dir().join(format!("rustfetch-bounded-2-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let f = dir.join("big.txt");
        fs::write(&f, vec![b'a'; 100]).unwrap();
        assert!(read_bounded(&f, 10).is_err());
        assert!(read_bounded(&f, 200).is_ok());
        fs::remove_file(&f).ok();
    }
}
