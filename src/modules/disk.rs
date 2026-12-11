//! `disk`: /proc/mounts semantics mirrored from upstream tag 2.72.0
//! (isPhysicalDevice filter, hideFolders, subvolume dedupe by source,
//! volume types, statx birth time). Remote-capable filesystems are
//! probed on worker threads with a deadline.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::sys::{statvfs, statx};
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded_lossy;
use crate::util::sanitize::sanitize_line;
use crate::util::size::{format_bytes, percent};

const LIMIT: u64 = 1024 * 1024;

const VOLUME_REGULAR: u8 = 1;
const VOLUME_EXTERNAL: u8 = 2;
const VOLUME_SUBVOLUME: u8 = 4;
const VOLUME_HIDDEN: u8 = 8;
const VOLUME_READONLY: u8 = 16;
/// Upstream default showTypes: Regular | External | Read-only.
const SHOW_TYPES: u8 = VOLUME_REGULAR | VOLUME_EXTERNAL | VOLUME_READONLY;

pub struct Mount {
    pub fstype: String,
    pub mount_point: String,
    pub source: String,
    pub options: String,
}

/// Unescape octal escapes such as \040 (space) in mount paths.
pub fn unescape_octal(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 4 <= b.len() {
            let hex = &s[i + 1..i + 4];
            if hex.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(v) = u8::from_str_radix(hex, 8) {
                    out.push(v);
                    i += 4;
                    continue;
                }
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parse mountinfo lines; options come from the head segment.
pub fn parse_mountinfo(text: &str) -> Vec<Mount> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(sep) = line.find(" - ") else {
            continue;
        };
        let (head, tail) = line.split_at(sep);
        let tail = &tail[3..];
        let head_parts: Vec<&str> = head.split_whitespace().collect();
        if head_parts.len() < 5 {
            continue;
        }
        let mut tail_parts = tail.split_whitespace();
        let fstype = tail_parts.next().unwrap_or("").to_string();
        let source = tail_parts.next().unwrap_or("").to_string();
        if fstype.is_empty() {
            continue;
        }
        out.push(Mount {
            fstype,
            mount_point: unescape_octal(head_parts[4]),
            source,
            options: head_parts.get(5).unwrap_or(&"").to_string(),
        });
    }
    out
}

/// Upstream `isPhysicalDevice`: the decisive pseudo-filesystem filter.
pub fn is_physical(m: &Mount) -> bool {
    // Always show the root path.
    if m.mount_point == "/" {
        return true;
    }
    if m.source == "none" {
        return false;
    }
    if m.fstype == "9p" {
        return m.options.contains("aname=drvfs");
    }
    if m.fstype == "zfs" || m.fstype == "fuse.sshfs" {
        return true;
    }
    // Pseudo filesystems have no device under /dev.
    if !m.source.starts_with("/dev/") {
        return false;
    }
    if m.fstype == "bcachefs" {
        return true;
    }
    let dev = &m.source[5..];
    if dev.starts_with("loop") || dev.starts_with("ram") || dev.starts_with("fd") {
        return false;
    }
    if m.mount_point.starts_with("/bedrock/") {
        return false;
    }
    true
}

/// Upstream hideFolders default: /efi:/boot:/boot/*.
fn is_hidden_folder(point: &str) -> bool {
    point == "/efi" || point == "/boot" || point.starts_with("/boot/")
}

fn is_removable(ctx: &Context, source: &str) -> bool {
    if !source.starts_with("/dev/") {
        return false;
    }
    let base = &source[5..];
    let part = ctx.path("sys/class/block").join(base);
    let Ok(resolved) = std::fs::canonicalize(&part) else {
        return false;
    };
    let parent = resolved.parent().map(|p| p.join("removable"));
    let Some(file) = parent else { return false };
    crate::util::bounded::read_trimmed(&file, 16)
        .map(|t| t.trim() == "1")
        .unwrap_or(false)
}

fn may_block(fstype: &str) -> bool {
    fstype == "zfs" || fstype == "fuse.sshfs" || fstype == "9p"
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let path = ctx.path("proc/self/mountinfo");
    let text = read_bounded_lossy(&path, LIMIT).map_err(|e| ModuleError::from_io(&path, e))?;
    let mounts = parse_mountinfo(&text);

    struct Disk<'a> {
        m: &'a Mount,
        volume_type: u8,
    }
    let mut disks: Vec<Disk> = Vec::new();
    let mut seen_sources: Vec<String> = Vec::new();
    for m in &mounts {
        if !is_physical(m) {
            continue;
        }
        if is_hidden_folder(&m.mount_point) {
            continue;
        }
        // Subvolume: same source seen before (catches btrfs subvolumes).
        let subvolume = seen_sources.contains(&m.source) && m.source != "drvfs";
        let mut vt = if subvolume {
            VOLUME_SUBVOLUME
        } else if is_removable(ctx, &m.source) {
            VOLUME_EXTERNAL
        } else {
            VOLUME_REGULAR
        };
        if m.options.split(',').any(|o| o == "ro") {
            vt |= VOLUME_READONLY;
        }
        seen_sources.push(m.source.clone());
        disks.push(Disk { m, volume_type: vt });
    }
    // Upstream default showTypes: skip Hidden / Subvolume-only entries.
    disks.retain(|d| d.volume_type & !SHOW_TYPES == 0);
    if disks.is_empty() {
        return Err(ModuleError::NotAvailable(
            "no real filesystems mounted".to_string(),
        ));
    }

    let mut entries = Vec::new();
    let mut remote_jobs = Vec::new();
    for d in &disks {
        if may_block(&d.m.fstype) {
            let path = ctx.path(d.m.mount_point.trim_start_matches('/'));
            remote_jobs.push((
                d,
                crate::util::timeout::with_timeout(
                    std::time::Duration::from_millis(700),
                    move || statvfs::disk_usage(&path).ok(),
                ),
            ));
        } else {
            let full = ctx.path(d.m.mount_point.trim_start_matches('/'));
            let usage = statvfs::disk_usage(&full).ok();
            let btime = statx::birth_time_ms(&full);
            entries.push(build_entry(d.m, d.volume_type, usage, btime, false));
        }
    }
    for (d, job) in remote_jobs {
        let usage = match job {
            (crate::util::timeout::Timeout::Completed, Some(Some(u))) => Some(u),
            _ => None, // timeout or failure: skip rather than hang
        };
        entries.push(build_entry(d.m, d.volume_type, usage, None, true));
    }
    Ok(entries)
}

fn cap_i64(v: u64) -> i64 {
    if v > i64::MAX as u64 {
        i64::MAX
    } else {
        v as i64
    }
}

fn volume_type_names(vt: u8) -> Vec<String> {
    let mut out = Vec::new();
    if vt & VOLUME_EXTERNAL != 0 {
        out.push("External");
    }
    if vt & VOLUME_SUBVOLUME != 0 {
        out.push("Subvolume");
    }
    if vt & VOLUME_HIDDEN != 0 {
        out.push("Hidden");
    }
    if vt & VOLUME_READONLY != 0 {
        out.push("Read-only");
    }
    if vt & VOLUME_REGULAR != 0 {
        out.push("Regular");
    }
    if out.is_empty() {
        out.push("Regular");
    }
    out.into_iter().map(String::from).collect()
}

fn build_entry(
    m: &Mount,
    vt: u8,
    usage: Option<(u64, u64, u64, u64)>,
    btime: Option<u64>,
    remote: bool,
) -> Entry {
    let point = sanitize_line(&m.mount_point);
    let key = if point == "/" {
        "Disk (/)".to_string()
    } else {
        format!("Disk ({point})")
    };
    let fs = sanitize_line(&m.fstype);
    let name = if m.source.starts_with("/dev/") {
        m.source.rsplit('/').next().unwrap_or("").to_string()
    } else {
        String::new()
    };
    let mount_from = sanitize_line(&m.source);

    match usage {
        Some((total, avail, files_total, files_free)) => {
            let used = total.saturating_sub(avail);
            let text = if total > 0 {
                format!(
                    "{} / {} ({}%) - {fs}",
                    format_bytes(used),
                    format_bytes(total),
                    percent(used as f64, total as f64)
                )
            } else {
                format!("0 B - {fs}")
            };
            // Upstream: when f_files < f_ffree (Windows fs in WSL) use 0.
            let (files_total, files_used) = if files_total >= files_free {
                (files_total, files_total - files_free)
            } else {
                (0, 0)
            };
            Entry::new(text)
                .key_arg("key", Value::Str(key))
                .field(
                    "bytes",
                    Value::Obj(vec![
                        ("free", Value::Int(cap_i64(avail))),
                        ("total", Value::Int(cap_i64(total))),
                    ]),
                )
                .field(
                    "files",
                    Value::Obj(vec![
                        ("total", Value::Int(cap_i64(files_total))),
                        ("used", Value::Int(cap_i64(files_used))),
                    ]),
                )
                .field("filesystem", Value::Str(fs))
                .field("mountpoint", Value::Str(point))
                .field("mountFrom", Value::Str(mount_from))
                .field("name", Value::Str(name))
                .field("volumeType", Value::List(volume_type_names(vt)))
                .field(
                    "createTime",
                    Value::Str(crate::sys::misc::format_timestamp(btime.unwrap_or(0) as i64)),
                )
        }
        None => Entry::new(if remote {
            "unavailable (timeout)".to_string()
        } else {
            "unavailable".to_string()
        })
        .key_arg("key", Value::Str(key))
        .field("filesystem", Value::Str(fs))
        .field("mountpoint", Value::Str(point)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mountinfo_and_octal() {
        assert_eq!(unescape_octal("/mnt\\040name"), "/mnt name");
        assert_eq!(unescape_octal("/plain"), "/plain");
        let text = "36 35 98:0 / / rw - ext4 /dev/sda1 rw\n42 36 0:44 / /proc rw,relatime - proc proc rw\n";
        let mounts = parse_mountinfo(text);
        assert_eq!(mounts.len(), 2);
        assert_eq!(mounts[0].fstype, "ext4");
        assert_eq!(mounts[0].source, "/dev/sda1");
        assert_eq!(mounts[0].options, "rw");
    }

    #[test]
    fn physical_filter_matches_upstream() {
        let root = Mount {
            fstype: "overlay".into(),
            mount_point: "/".into(),
            source: "overlay".into(),
            options: "rw".into(),
        };
        let tmpfs = Mount {
            fstype: "tmpfs".into(),
            mount_point: "/dev".into(),
            source: "tmpfs".into(),
            options: "rw".into(),
        };
        let real = Mount {
            fstype: "ext4".into(),
            mount_point: "/home".into(),
            source: "/dev/sda1".into(),
            options: "rw".into(),
        };
        let loopdev = Mount {
            fstype: "squashfs".into(),
            mount_point: "/snap".into(),
            source: "/dev/loop0".into(),
            options: "ro".into(),
        };
        assert!(is_physical(&root));
        assert!(!is_physical(&tmpfs));
        assert!(is_physical(&real));
        assert!(!is_physical(&loopdev));
    }
}
