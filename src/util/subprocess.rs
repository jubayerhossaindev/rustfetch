//! Fixed-argv subprocess runner with hard timeout. No shell is involved,
//! so untrusted data can never be interpreted as shell syntax.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Run `argv[0]` with the remaining arguments, capturing stdout.
/// Returns `None` on spawn failure, non-zero exit or timeout.
/// The child is killed on deadline; output larger than 1 MiB is truncated.
pub fn run_captured(argv: &[&str], timeout: Duration) -> Option<String> {
    let mut child = Command::new(argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let out = child.stdout.take()?;
                let mut buf = Vec::new();
                let _ = out.take(1024 * 1024).read_to_end(&mut buf);
                if !status.success() {
                    return None;
                }
                return Some(String::from_utf8_lossy(&buf).into_owned());
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(4));
            }
            Err(_) => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn captures_stdout() {
        let out = run_captured(&["echo", "hello"], Duration::from_secs(2));
        assert_eq!(out.as_deref(), Some("hello\n"));
    }

    #[test]
    fn kills_on_timeout() {
        let out = run_captured(&["sleep", "5"], Duration::from_millis(300));
        assert_eq!(out, None);
    }

    #[test]
    fn missing_binary_is_none() {
        let out = run_captured(
            &["rustfetch-definitely-not-a-binary-xyz"],
            Duration::from_secs(1),
        );
        assert_eq!(out, None);
    }
}
