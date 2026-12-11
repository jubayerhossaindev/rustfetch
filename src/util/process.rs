//! Process tree helpers for shell/terminal detection.
//!
//! All reads go through the fixture root so tests can fake /proc.

use crate::context::Context;
use crate::util::bounded::read_bounded_lossy;
use crate::util::sanitize::sanitize_line;

/// One row of `/proc/<pid>/stat`.
#[derive(Debug, Clone)]
pub struct ProcStat {
    pub pid: u32,
    pub comm: String,
    pub ppid: u32,
    /// Controlling terminal device number (field 7); 0 when none.
    pub tty_nr: u64,
}

/// (comm name, parent pid, tty) from `/proc/<pid>/stat`. The comm field can
/// contain spaces and parentheses, so comm is between the FIRST '(' and
/// the LAST ')', and numeric fields resume right after the LAST ')'.
pub fn stat_fields(ctx: &Context, pid: u32) -> Option<ProcStat> {
    let text = read_bounded_lossy(&ctx.path(&format!("proc/{pid}/stat")), 8 * 1024).ok()?;
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    if close < open {
        return None;
    }
    let comm = text[open + 1..close].to_string();
    let rest = text.get(close + 2..)?;
    let mut tokens = rest.split_whitespace();
    // rest: state ppid pgrp session tty_nr ...
    let _state = tokens.next()?;
    let ppid: u32 = tokens.next()?.parse().ok()?;
    let _pgrp = tokens.next()?;
    let _session = tokens.next()?;
    let tty_nr: u64 = tokens.next().unwrap_or("0").parse().unwrap_or(0);
    Some(ProcStat {
        pid,
        comm: sanitize_line(&comm),
        ppid,
        tty_nr,
    })
}

/// The owning uid of `/proc/<pid>`; used to skip other users' processes.
pub fn uid_of(ctx: &Context, pid: u32) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(ctx.path(&format!("proc/{pid}")))
        .map(|m| m.uid())
        .ok()
}

/// Walk the parent chain starting at `start_pid`, bounded by depth and
/// cycles. Missing processes (raced exit) end the walk quietly.
pub fn walk_ancestors(ctx: &Context, start_pid: u32, max_depth: usize) -> Vec<ProcStat> {
    let mut out = Vec::new();
    let mut pid = start_pid;
    for _ in 0..max_depth {
        if pid == 0 {
            break;
        }
        let Some(stat) = stat_fields(ctx, pid) else {
            break;
        };
        if out.iter().any(|s: &ProcStat| s.pid == pid) {
            break; // cycle guard
        }
        pid = stat.ppid;
        out.push(stat);
    }
    out
}

/// (pid, comm) for every process owned by the current effective uid.
pub fn list_same_uid_processes(ctx: &Context, euid: u32) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(ctx.path("proc")) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        if uid_of(ctx, pid) == Some(euid) {
            if let Some(stat) = stat_fields(ctx, pid) {
                out.push((pid, stat.comm));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::fs;

    #[test]
    fn parses_stat_with_parens_in_comm() {
        let dir = std::env::temp_dir().join(format!("rustfetch-proc-{}", std::process::id()));
        fs::create_dir_all(dir.join("proc/42")).unwrap();
        fs::write(dir.join("proc/42/stat"), "42 (weird (sh)ell) S 41 0 0 7\n").unwrap();
        fs::create_dir_all(dir.join("proc/41")).unwrap();
        fs::write(dir.join("proc/41/stat"), "41 (bash) S 1 0 0 0\n").unwrap();
        let ctx = Context::with_env(dir.clone(), HashMap::new(), true);
        let s42 = stat_fields(&ctx, 42).unwrap();
        assert_eq!(s42.comm, "weird (sh)ell");
        assert_eq!(s42.ppid, 41);
        assert_eq!(s42.tty_nr, 7);
        let chain = walk_ancestors(&ctx, 42, 8);
        assert_eq!(chain.len(), 2);
        assert_eq!(chain[0].pid, 42);
        assert_eq!(chain[1].comm, "bash");
        fs::remove_dir_all(dir).ok();
    }
}
