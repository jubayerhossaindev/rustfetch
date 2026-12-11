//! `localip`: getifaddrs; loopback skipped; only default-route interfaces
//! by default. Text `IP/prefix` per interface; JSON per-interface objects.

use crate::context::Context;
use crate::modules::ModuleOptions;
use crate::sys::ifaddrs::{self, Addr};
use crate::types::{Entry, ModuleError, Value};
use crate::util::bounded::read_bounded_lossy;
use crate::util::sanitize::sanitize_line;

/// Interfaces holding the default v4 (from /proc/net/route) and v6
/// (from /proc/net/ipv6_route) routes.
pub fn default_interfaces(ctx: &Context) -> (Vec<String>, Vec<String>) {
    let mut v4 = Vec::new();
    if let Ok(text) = read_bounded_lossy(&ctx.path("proc/net/route"), 64 * 1024) {
        for line in text.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 8 && parts[1] == "00000000" && !v4.contains(&parts[0].to_string()) {
                v4.push(parts[0].to_string());
            }
        }
    }
    let mut v6 = Vec::new();
    if let Ok(text) = read_bounded_lossy(&ctx.path("proc/net/ipv6_route"), 64 * 1024) {
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 10
                && parts[0] == "00000000000000000000000000000000"
                && parts[1] == "00"
                && !v6.contains(&parts[9].to_string())
            {
                v6.push(parts[9].to_string());
            }
        }
    }
    (v4, v6)
}

fn link_local_v6(b: &[u8; 16]) -> bool {
    b[0] == 0xfe && (b[1] & 0xc0) == 0x80
}

pub fn detect(ctx: &Context, _opts: &ModuleOptions) -> Result<Vec<Entry>, ModuleError> {
    let (def_v4, def_v6) = default_interfaces(ctx);
    let has_default = !def_v4.is_empty() || !def_v6.is_empty();

    // Group addresses per interface, keeping first-seen order.
    let mut order: Vec<String> = Vec::new();
    let mut v4: Vec<(String, String)> = Vec::new();
    let mut v6: Vec<(String, String)> = Vec::new();
    for iface in ifaddrs::interfaces() {
        if iface.name == "lo" {
            continue;
        }
        if !order.contains(&iface.name) {
            order.push(iface.name.clone());
        }
        match iface.addr {
            Addr::V4(ip, prefix) => {
                let text = format!("{}.{}.{}.{}/{}", ip[0], ip[1], ip[2], ip[3], prefix);
                v4.push((iface.name.clone(), sanitize_line(&text)));
            }
            Addr::V6(ip, prefix) => {
                if link_local_v6(&ip) {
                    continue;
                }
                v6.push((
                    iface.name.clone(),
                    sanitize_line(&format!("{}/{}", ifaddrs::fmt_ipv6(&ip), prefix)),
                ));
            }
        }
    }
    if has_default {
        order.retain(|n| def_v4.contains(n) || def_v6.contains(n));
    }
    if order.is_empty() {
        return Err(ModuleError::NotAvailable(
            "no network address found".to_string(),
        ));
    }

    let mut entries = Vec::new();
    for name in &order {
        let v4_list: Vec<String> = v4
            .iter()
            .filter(|(i, _)| i == name)
            .map(|(_, t)| t.clone())
            .collect();
        let v6_list: Vec<String> = v6
            .iter()
            .filter(|(i, _)| i == name)
            .map(|(_, t)| t.clone())
            .collect();
        if v4_list.is_empty() && v6_list.is_empty() {
            continue;
        }
        let mut parts = v4_list.clone();
        parts.extend(v6_list.iter().cloned());
        let mut default_route = Vec::new();
        if def_v4.contains(name) {
            default_route.push(("ipv4", Value::Bool(true)));
        }
        if def_v6.contains(name) {
            default_route.push(("ipv6", Value::Bool(true)));
        }
        let mut entry = Entry::new(parts.join(" "))
            .key_arg("key", Value::Str(format!("Local IP ({name})")))
            .field("name", Value::Str(name.clone()))
            .field("defaultRoute", Value::Obj(default_route));
        if !v4_list.is_empty() {
            entry = entry.field("ipv4", Value::Str(v4_list.join(" ")));
        }
        if !v6_list.is_empty() {
            entry = entry.field("ipv6", Value::Str(v6_list.join(" ")));
        }
        entries.push(entry);
    }
    if entries.is_empty() {
        return Err(ModuleError::NotAvailable(
            "no network address found".to_string(),
        ));
    }
    Ok(entries)
}
