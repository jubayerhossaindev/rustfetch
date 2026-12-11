//! `getifaddrs(3)` wrapper: IPv4/IPv6 addresses with prefix length.

pub struct IfAddr {
    pub name: String,
    pub addr: Addr,
}

pub enum Addr {
    V4([u8; 4], u8),
    V6([u8; 16], u8),
}

/// Collect interface addresses; empty when getifaddrs fails.
pub fn interfaces() -> Vec<IfAddr> {
    let mut out = Vec::new();
    let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: `ifap` receives the head of a linked list allocated by
    // getifaddrs(3). Every return path below calls freeifaddrs on it.
    let rc = unsafe { libc::getifaddrs(&mut ifap) };
    if rc != 0 {
        return out;
    }
    let mut cur = ifap;
    while !cur.is_null() {
        // SAFETY: `cur` is a valid node from the list returned by getifaddrs.
        let node = unsafe { &*cur };
        let name = if node.ifa_name.is_null() {
            String::new()
        } else {
            // SAFETY: NUL-terminated interface name owned by the list.
            unsafe {
                std::ffi::CStr::from_ptr(node.ifa_name)
                    .to_string_lossy()
                    .into_owned()
            }
        };
        if !node.ifa_addr.is_null() {
            // SAFETY: ifa_addr points to a sockaddr whose family we check
            // before casting to sockaddr_in / sockaddr_in6.
            let fam = unsafe { (*node.ifa_addr).sa_family } as i32;
            let sa = node.ifa_addr;
            if fam == libc::AF_INET {
                // SAFETY: family checked AF_INET above.
                let sin = unsafe { &*sa.cast::<libc::sockaddr_in>() };
                let ip = raw_bytes(&sin.sin_addr, 4);
                let prefix = prefix_of(node.ifa_netmask);
                out.push(IfAddr {
                    name,
                    addr: Addr::V4(ip.try_into().unwrap_or([0; 4]), prefix),
                });
            } else if fam == libc::AF_INET6 {
                // SAFETY: family checked AF_INET6 above.
                let sin6 = unsafe { &*sa.cast::<libc::sockaddr_in6>() };
                let ip = raw_bytes(&sin6.sin6_addr, 16);
                let prefix = prefix_of(node.ifa_netmask);
                out.push(IfAddr {
                    name,
                    addr: Addr::V6(ip.try_into().unwrap_or([0; 16]), prefix),
                });
            }
        }
        cur = node.ifa_next;
    }
    // SAFETY: head pointer from getifaddrs, freed exactly once.
    unsafe { libc::freeifaddrs(ifap) };
    out
}

/// Copy `n` bytes of a socket address member (memory order = network order).
fn raw_bytes<T>(t: &T, n: usize) -> Vec<u8> {
    // SAFETY: `t` is a valid in_addr/in6_addr; we read n bytes from it.
    unsafe { std::slice::from_raw_parts(t as *const T as *const u8, n) }.to_vec()
}

fn prefix_of(nm: *const libc::sockaddr) -> u8 {
    if nm.is_null() {
        return 0;
    }
    // SAFETY: netmask family checked before casting, same as above.
    let fam = unsafe { (*nm).sa_family } as i32;
    if fam == libc::AF_INET {
        // SAFETY: family checked AF_INET.
        let m = unsafe { &*nm.cast::<libc::sockaddr_in>() };
        ones(&raw_bytes(&m.sin_addr, 4))
    } else if fam == libc::AF_INET6 {
        // SAFETY: family checked AF_INET6.
        let m = unsafe { &*nm.cast::<libc::sockaddr_in6>() };
        ones(&raw_bytes(&m.sin6_addr, 16))
    } else {
        0
    }
}

fn ones(b: &[u8]) -> u8 {
    b.iter().map(|x| x.count_ones() as u8).sum()
}

/// RFC 5952 style IPv6 text with `::` compression.
pub fn fmt_ipv6(b: &[u8; 16]) -> String {
    let groups: Vec<u32> = (0..8)
        .map(|i| ((b[2 * i] as u32) << 8) | b[2 * i + 1] as u32)
        .collect();
    let (mut start, mut len) = (None, 0usize);
    let mut i = 0;
    while i < 8 {
        if groups[i] == 0 {
            let mut j = i;
            while j < 8 && groups[j] == 0 {
                j += 1;
            }
            if j - i > len {
                len = j - i;
                start = Some(i);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    if len < 2 {
        start = None;
    }
    let mut s = String::new();
    let mut i = 0;
    while i < 8 {
        if start == Some(i) {
            s.push_str("::");
            i += len;
            continue;
        }
        s.push_str(&format!("{:x}", groups[i]));
        if i < 7 && start != Some(i + 1) {
            s.push(':');
        }
        i += 1;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv6_formatting() {
        assert_eq!(fmt_ipv6(&[0u8; 16]), "::");
        let mut lo = [0u8; 16];
        lo[15] = 1;
        assert_eq!(fmt_ipv6(&lo), "::1");
        let mut a = [0u8; 16];
        a[0] = 0x20;
        a[1] = 0x01;
        a[2] = 0x0d;
        a[3] = 0xb8;
        a[15] = 0x10;
        assert_eq!(fmt_ipv6(&a), "2001:db8::10");
    }
}
