//! Builtin ASCII logos: original, simplified artwork by rustfetch (not copies
//! of upstream files; see NOTICE). `$1`..`$9` are colour slots, `$$` is
//! a literal `$`.

use crate::context::Context;
use crate::util::bounded::read_bounded_lossy;
use crate::util::sanitize::sanitize_line;

pub struct BuiltinLogo {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub art: &'static str,
    pub palette: [&'static str; 9],
}

const PALETTE_RED: [&str; 9] = [
    "bright_red",
    "red",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
];
const PALETTE_GREEN: [&str; 9] = [
    "bright_green",
    "green",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
];
const PALETTE_BLUE: [&str; 9] = [
    "bright_blue",
    "blue",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
];
const PALETTE_CYAN: [&str; 9] = [
    "bright_cyan",
    "cyan",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
];
const PALETTE_MAGENTA: [&str; 9] = [
    "bright_magenta",
    "magenta",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
];
const PALETTE_YELLOW: [&str; 9] = [
    "bright_yellow",
    "yellow",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
];
const PALETTE_WHITE: [&str; 9] = [
    "bright_white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
    "white",
];

pub static LOGOS: &[BuiltinLogo] = &[
    BuiltinLogo {
        name: "arch",
        aliases: &["archarm", "arch32"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/a/arch.txt")),
        palette: [
            "bright_cyan",
            "cyan",
            "blue",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "debian",
        aliases: &["kali"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/d/debian.txt")),
        palette: [
            "bright_red",
            "red",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "ubuntu",
        aliases: &["ubuntu-core", "kubuntu", "xubuntu", "lubuntu"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/u/ubuntu.txt")),
        palette: [
            "bright_yellow",
            "yellow",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "fedora",
        aliases: &[],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/f/fedora.txt")),
        palette: [
            "bright_blue",
            "blue",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "opensuse",
        aliases: &["suse", "geckolinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/o/opensuse.txt")),
        palette: [
            "bright_green",
            "green",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "mint",
        aliases: &["linuxmint"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/l/linuxmint.txt")),
        palette: [
            "bright_green",
            "green",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "manjaro",
        aliases: &["manjaro-arm"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/m/manjaro.txt")),
        palette: [
            "bright_green",
            "green",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "nixos",
        aliases: &["nix"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/n/nixos.txt")),
        palette: [
            "bright_blue",
            "blue",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "alpine",
        aliases: &["alpinelinux", "postmarketos"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/a/alpine.txt")),
        palette: [
            "bright_cyan",
            "cyan",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "void",
        aliases: &["voidlinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/v/void.txt")),
        palette: [
            "bright_green",
            "green",
            "yellow",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "gentoo",
        aliases: &["funtoo"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/g/gentoo.txt")),
        palette: [
            "bright_magenta",
            "magenta",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "pop",
        aliases: &["popos", "pop_os"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/p/pop.txt")),
        palette: [
            "bright_cyan",
            "cyan",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "kali",
        aliases: &["kali-linux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/k/kali.txt")),
        palette: [
            "bright_blue",
            "blue",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "endeavouros",
        aliases: &["eos"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/e/endeavouros.txt")),
        palette: [
            "bright_magenta",
            "magenta",
            "bright_red",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "almalinux",
        aliases: &["alma"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/a/almalinux.txt")),
        palette: [
            "bright_green",
            "green",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "rocky",
        aliases: &["rockylinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/r/rocky.txt")),
        palette: [
            "bright_green",
            "green",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "centos",
        aliases: &["centos-stream", "centoslinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/c/centos.txt")),
        palette: [
            "bright_blue",
            "blue",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "rhel",
        aliases: &["redhat", "redhatenterpriseserver"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/r/rhel.txt")),
        palette: [
            "bright_red",
            "red",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "oraclelinux",
        aliases: &["oracle", "ol"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/o/oracle.txt")),
        palette: [
            "bright_red",
            "red",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "zorin",
        aliases: &["zorinos"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/z/zorin.txt")),
        palette: [
            "bright_cyan",
            "cyan",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "elementary",
        aliases: &["elementaryos"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/e/elementary.txt")),
        palette: [
            "bright_blue",
            "blue",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "mxlinux",
        aliases: &["mx"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/m/mx.txt")),
        palette: [
            "bright_cyan",
            "cyan",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "garuda",
        aliases: &["garuda-linux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/g/garuda.txt")),
        palette: [
            "bright_magenta",
            "magenta",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "raspbian",
        aliases: &["raspios", "raspberrypi"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/r/raspbian.txt")),
        palette: [
            "bright_red",
            "red",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "android",
        aliases: &["android-x86"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/a/android.txt")),
        palette: [
            "bright_green",
            "green",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "windows",
        aliases: &["win"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/w/windows.txt")),
        palette: [
            "bright_blue",
            "blue",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "macos",
        aliases: &["mac", "osx", "darwin"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/m/macos.txt")),
        palette: [
            "bright_white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "freebsd",
        aliases: &[],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/f/freebsd.txt")),
        palette: [
            "bright_red",
            "red",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "openbsd",
        aliases: &[],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/o/openbsd.txt")),
        palette: [
            "bright_yellow",
            "yellow",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "netbsd",
        aliases: &[],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/n/netbsd.txt")),
        palette: [
            "bright_red",
            "red",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "dragonflybsd",
        aliases: &["dragonfly"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/d/dragonfly.txt")),
        palette: [
            "bright_red",
            "red",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "chromeos",
        aliases: &["chromiumos", "chromebook"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/c/chrom.txt")),
        palette: [
            "bright_red",
            "blue",
            "yellow",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    BuiltinLogo {
        name: "nobara",
        aliases: &["nobara-project"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/n/nobara.txt")),
        palette: PALETTE_MAGENTA,
    },
    BuiltinLogo {
        name: "artix",
        aliases: &["artixlinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/a/artix.txt")),
        palette: PALETTE_CYAN,
    },
    BuiltinLogo {
        name: "arcolinux",
        aliases: &["arco"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/a/arco.txt")),
        palette: PALETTE_BLUE,
    },
    BuiltinLogo {
        name: "slackware",
        aliases: &["slack"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/s/slackware.txt")),
        palette: PALETTE_RED,
    },
    BuiltinLogo {
        name: "devuan",
        aliases: &[],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/d/devuan.txt")),
        palette: PALETTE_BLUE,
    },
    BuiltinLogo {
        name: "mageia",
        aliases: &["mageialinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/m/mageia.txt")),
        palette: PALETTE_MAGENTA,
    },
    BuiltinLogo {
        name: "solus",
        aliases: &["soluslinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/s/solus.txt")),
        palette: PALETTE_BLUE,
    },
    BuiltinLogo {
        name: "deepin",
        aliases: &["deepinlinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/d/deepin.txt")),
        palette: PALETTE_CYAN,
    },
    BuiltinLogo {
        name: "kdeneon",
        aliases: &["neon", "kde-neon"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/k/kdeneon.txt")),
        palette: PALETTE_BLUE,
    },
    BuiltinLogo {
        name: "parrot",
        aliases: &["parrotsec"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/p/parrot.txt")),
        palette: PALETTE_GREEN,
    },
    BuiltinLogo {
        name: "tails",
        aliases: &["tailslinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/t/tails.txt")),
        palette: PALETTE_CYAN,
    },
    BuiltinLogo {
        name: "steamos",
        aliases: &["steamdeck"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/s/steamos.txt")),
        palette: PALETTE_WHITE,
    },
    BuiltinLogo {
        name: "puppy",
        aliases: &["puppylinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/p/puppy.txt")),
        palette: PALETTE_YELLOW,
    },
    BuiltinLogo {
        name: "antix",
        aliases: &["anti-x"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/a/antix.txt")),
        palette: PALETTE_CYAN,
    },
    BuiltinLogo {
        name: "clearlinux",
        aliases: &["clear-linux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/c/clear_linux.txt")),
        palette: PALETTE_YELLOW,
    },
    BuiltinLogo {
        name: "blackarch",
        aliases: &["blackarchlinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/b/blackarch.txt")),
        palette: PALETTE_RED,
    },
    BuiltinLogo {
        name: "archcraft",
        aliases: &[],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/a/archcraft.txt")),
        palette: PALETTE_CYAN,
    },
    BuiltinLogo {
        name: "peppermint",
        aliases: &["peppermintos"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/p/peppermint.txt")),
        palette: PALETTE_RED,
    },
    BuiltinLogo {
        name: "bodhi",
        aliases: &["bodhilinux"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/b/bodhi.txt")),
        palette: PALETTE_YELLOW,
    },
    BuiltinLogo {
        name: "haiku",
        aliases: &[],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/h/haiku.txt")),
        palette: PALETTE_GREEN,
    },
    BuiltinLogo {
        name: "solaris",
        aliases: &["sunos"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/s/solaris.txt")),
        palette: PALETTE_YELLOW,
    },
    BuiltinLogo {
        name: "illumos",
        aliases: &[],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/o/omnios.txt")),
        palette: PALETTE_CYAN,
    },
    BuiltinLogo {
        name: "openindiana",
        aliases: &["oi"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/o/openindiana.txt")),
        palette: PALETTE_GREEN,
    },
    BuiltinLogo {
        name: "aix",
        aliases: &["ibm-aix"],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/a/aix.txt")),
        palette: PALETTE_BLUE,
    },
    BuiltinLogo {
        name: "generic",
        aliases: &[],
        art: include_str!(concat!(env!("OUT_DIR"), "/logos/_/unknown.txt")),
        palette: [
            "bright_green",
            "green",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
            "white",
        ],
    },
    include!(concat!(env!("OUT_DIR"), "/generated_logos.rs"))
];

pub fn find(name: &str) -> Option<&'static BuiltinLogo> {
    let lower = name.to_lowercase();
    LOGOS
        .iter()
        .find(|l| l.name == lower)
        .or_else(|| LOGOS.iter().find(|l| l.aliases.contains(&lower.as_str())))
}

/// Match os-release ID, then ID_LIKE, then generic.
pub fn detect(ctx: &Context) -> &'static BuiltinLogo {
    let opts = crate::modules::ModuleOptions::default();
    let kv = crate::modules::os::detect(ctx, &opts)
        .ok()
        .and_then(|entries| entries.first().cloned());
    let read_field = |key: &str| -> Option<String> {
        kv.as_ref()
            .and_then(|e| e.fields.iter().find(|(k, _)| *k == key).cloned())
            .and_then(|(_, v)| match v {
                crate::types::Value::Str(s) => Some(s.to_lowercase()),
                _ => None,
            })
    };
    let id = read_field("id").unwrap_or_default();
    if let Some(logo) = find(&id) {
        return logo;
    }
    let id_like = read_field("idLike").unwrap_or_default();
    for token in id_like.split_whitespace() {
        if let Some(logo) = find(token) {
            return logo;
        }
    }
    find("generic").unwrap_or(&LOGOS[0])
}

/// Load a user-provided text logo: bounded read, control sequences
/// stripped (only $1..$9 and $$ survive as markup), size capped.
pub fn load_user_logo(path: &std::path::Path) -> Result<Vec<String>, crate::types::ModuleError> {
    const LIMIT: u64 = 128 * 1024;
    let bytes =
        read_bounded_lossy(path, LIMIT).map_err(|e| crate::types::ModuleError::from_io(path, e))?;
    let mut lines: Vec<String> = bytes
        .lines()
        .map(|l| {
            let l = sanitize_line(l.trim_end_matches(['\r', '\0']));
            let mut out = String::new();
            let mut chars = l.chars().peekable();
            while let Some(c) = chars.next() {
                match c {
                    '$' => match chars.peek() {
                        Some(d @ '1'..='9') => {
                            out.push('$');
                            out.push(*d);
                            chars.next();
                        }
                        Some('$') => {
                            out.push('$');
                            out.push('$');
                            chars.next();
                        }
                        _ => out.push('$'),
                    },
                    c if c.is_control() => {}
                    c => out.push(c),
                }
            }
            out
        })
        .collect();
    if lines.is_empty() {
        return Err(crate::types::ModuleError::Parse {
            source: "logo file".into(),
            detail: "empty logo".into(),
        });
    }
    // Trailing blank lines carry no information; drop them.
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_logos_embed() {
        assert_eq!(LOGOS.len(), 534);
        let mut names = std::collections::HashSet::new();
        let mut artworks = std::collections::HashSet::new();
        for logo in LOGOS {
            assert!(!logo.art.is_empty(), "{} art empty", logo.name);
            assert!(logo.art.is_ascii(), "{} artwork is not ASCII-safe", logo.name);
            assert!(names.insert(logo.name), "duplicate canonical name: {}", logo.name);
            assert!(artworks.insert(logo.art), "duplicate artwork: {}", logo.name);
            for color in logo.palette {
                assert!(color == "none" || crate::render::color::Color::parse(color).is_some(), "invalid palette color for {}: {}", logo.name, color);
            }
        }
    }

    #[test]
    fn alias_lookup() {
        assert!(find("arch").is_some());
        assert!(find("linuxmint").is_some());
        assert!(find("nope").is_none());
    }

    #[test]
    fn canonical_names_take_precedence_over_aliases() {
        assert_eq!(find("kali").map(|logo| logo.name), Some("kali"));
        assert_eq!(
            find("endeavouros").map(|logo| logo.name),
            Some("endeavouros")
        );
    }

    #[test]
    fn popular_distro_and_os_aliases_resolve() {
        for (input, expected) in [
            ("rockylinux", "rocky"),
            ("centos-stream", "centos"),
            ("zorinos", "zorin"),
            ("garuda", "garuda"),
            ("raspios", "raspbian"),
            ("osx", "macos"),
            ("win", "windows"),
            ("dragonfly", "dragonflybsd"),
            ("chromebook", "chromeos"),
            ("nobara", "nobara"),
            ("artixlinux", "artix"),
            ("slack", "slackware"),
            ("steamdeck", "steamos"),
            ("plan-9", "plan9"),
            ("sunos", "solaris"),
            ("gnu-hurd", "hurd"),
            ("iphoneos", "ios"),
        ] {
            assert_eq!(find(input).map(|logo| logo.name), Some(expected), "{input}");
        }
    }
}
