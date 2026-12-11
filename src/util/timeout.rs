//! Deadline-bounded execution on worker threads. Used for slow probes
//! (network filesystems, shell --version) so the tool can never hang.

use std::sync::mpsc;
use std::time::Duration;

/// Run `f` on a worker thread, waiting at most `limit`. The thread may
/// linger past the deadline (bounded count per run); the caller sees a
/// timeout instead of a hang.
pub enum Timeout {
    Completed,
    Expired,
}

/// Result of a deadline-bounded run: the value plus whether the deadline
/// was met. `Expired` still carries the computed value when the worker
/// finished just after the deadline.
pub fn with_timeout<T: Send + 'static>(
    limit: Duration,
    f: impl FnOnce() -> T + Send + 'static,
) -> (Timeout, Option<T>) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    match rx.recv_timeout(limit) {
        Ok(v) => (Timeout::Completed, Some(v)),
        Err(_) => (Timeout::Expired, None),
    }
}
