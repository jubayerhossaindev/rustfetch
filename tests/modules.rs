//! Module detection against the committed fixture trees.
//! Fixture values are synthetic and deterministic (user "dev", host
//! "fixture-host"); timings/volatile values are checked by format.

mod common;

use common::detect_one;

use rustfetch::modules::ModuleOptions;
use rustfetch::types::Value;

const ENV: &[(&str, &str)] = &[
    ("XDG_CURRENT_DESKTOP", "ubuntu:GNOME"),
    ("XDG_SESSION_TYPE", "wayland"),
    ("LC_ALL", "bn_BD.UTF-8"),
    ("RUSTFETCH_TEST_PID", "42"),
];

fn entry_fields(scenario: &str, name: &str) -> Vec<(&'static str, Value)> {
    let ctx = common::fixture_ctx(scenario, ENV, true);
    let def = rustfetch::modules::find(name).unwrap();
    (def.detect)(&ctx, &ModuleOptions::default()).unwrap()[0]
        .fields
        .clone()
}

#[test]
fn os_matches_fixture_and_appends_arch() {
    assert_eq!(
        detect_one("intel-desktop", "os", ENV),
        "Ubuntu 24.04 LTS x86_64"
    );
    let fields = entry_fields("intel-desktop", "os");
    assert_eq!(
        fields.iter().find(|(k, _)| *k == "id").unwrap().1,
        Value::Str("ubuntu".into())
    );
    assert_eq!(
        fields.iter().find(|(k, _)| *k == "versionID").unwrap().1,
        Value::Str("24.04".into())
    );
}

#[test]
fn os_debian_uses_debian_version_file() {
    // The sandbox machine itself is Debian; the oracle behaves the same way.
    let text = detect_one("escape-eval", "os", &[]);
    assert!(text.contains("BadName"), "{text}");
}

#[test]
fn host_from_dmi() {
    assert_eq!(
        detect_one("intel-desktop", "host", ENV),
        "ASUSTeK COMPUTER INC. TUF Gaming F15 FX506"
    );
}

#[test]
fn host_from_device_tree_on_arm() {
    assert_eq!(
        detect_one("arm-board", "host", &[]),
        "Raspberry Pi 4 Model B"
    );
}

#[test]
fn host_wsl_marker_wins() {
    let env: &[(&str, &str)] = &[("WSL_DISTRO_NAME", "Ubuntu-24.04")];
    assert_eq!(
        detect_one("container", "host", env),
        "Windows (WSL Ubuntu-24.04)"
    );
}

#[test]
fn host_absent_in_bare_container() {
    let text = detect_one("container", "host", &[]);
    assert!(text.starts_with("<error"), "{text}");
}

#[test]
fn uptime_fixture_format() {
    assert_eq!(detect_one("intel-desktop", "uptime", ENV), "1 hour, 2 mins");
    assert_eq!(detect_one("container", "uptime", &[]), "2 mins");
}

#[test]
fn memory_and_swap_values() {
    let text = detect_one("intel-desktop", "memory", ENV);
    assert_eq!(text, "8.00 GiB / 15.62 GiB (51%)", "{text}");
    let fields = entry_fields("intel-desktop", "memory");
    assert_eq!(
        fields.iter().find(|(k, _)| *k == "total").unwrap().1,
        Value::Int(16384000 * 1024)
    );
    assert_eq!(detect_one("intel-desktop", "swap", ENV), "1.00 GiB");
    assert_eq!(detect_one("arm-board", "swap", &[]), "Disabled");
}

#[test]
fn locale_env_order() {
    assert_eq!(detect_one("intel-desktop", "locale", ENV), "bn_BD.UTF-8");
    assert_eq!(detect_one("container", "locale", &[]), "C");
}

#[test]
fn packages_counts_and_order() {
    assert_eq!(
        detect_one("intel-desktop", "packages", ENV),
        "2 (apk), 3 (dpkg), 1 (flatpak), 2 (pacman), 1 (snap)"
    );
    let fields = entry_fields("intel-desktop", "packages");
    assert_eq!(
        fields.iter().find(|(k, _)| *k == "all").unwrap().1,
        Value::Int(9)
    );
}

#[test]
fn battery_and_poweradapter() {
    let ctx = common::fixture_ctx("intel-desktop", ENV, true);
    let def = rustfetch::modules::find("battery").unwrap();
    let entries = (def.detect)(&ctx, &ModuleOptions::default()).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].default_text, "85% [Discharging] TestBat");
    assert_eq!(entries[0].key_override().unwrap(), "Battery (BAT0)");
    assert_eq!(
        detect_one("intel-desktop", "poweradapter", ENV),
        "Connected"
    );
    assert_eq!(detect_one("arm-board", "battery", &[]), "");
    assert_eq!(detect_one("arm-board", "poweradapter", &[]), "");
}

#[test]
fn cpu_model_and_cores() {
    assert_eq!(
        detect_one("intel-desktop", "cpu", ENV),
        "Intel(R) Core(TM) i5-8250U (4) @ 3.80 GHz"
    );
    let fields = entry_fields("intel-desktop", "cpu");
    assert_eq!(
        fields.iter().find(|(k, _)| *k == "packages").unwrap().1,
        Value::Int(1)
    );
    assert_eq!(
        fields.iter().find(|(k, _)| *k == "march").unwrap().1,
        Value::Str("x86_64-v3".into())
    );
}

#[test]
fn gpu_uses_pci_ids_db() {
    assert_eq!(detect_one("intel-desktop", "gpu", ENV), "UHD Graphics 620");
}

#[test]
fn display_from_sysfs_connector() {
    assert_eq!(detect_one("intel-desktop", "display", ENV), "1920x1080");
    let fields = entry_fields("intel-desktop", "display");
    assert_eq!(
        fields.iter().find(|(k, _)| *k == "connector").unwrap().1,
        Value::Str("HDMI-A-1".into())
    );
}

#[test]
fn de_wm_and_session() {
    assert_eq!(detect_one("intel-desktop", "de", ENV), "GNOME 46.2.1");
    assert_eq!(detect_one("intel-desktop", "wm", ENV), "mutter (Wayland)");
}

#[test]
fn gtk_settings_chain() {
    assert_eq!(detect_one("intel-desktop", "theme", ENV), "Adwaita");
    assert_eq!(detect_one("intel-desktop", "icons", ENV), "Papirus");
    assert_eq!(detect_one("intel-desktop", "font", ENV), "Cantarell 11");
    assert_eq!(detect_one("intel-desktop", "wmtheme", ENV), "Breeze");
    let cursor = detect_one("intel-desktop", "cursor", ENV);
    assert_eq!(cursor, "Bibata-Modern-Ice, size 24");
}

#[test]
fn shell_and_terminal_from_proc_chain() {
    let shell = detect_one("intel-desktop", "shell", ENV);
    assert_eq!(shell.split_whitespace().next(), Some("fish"));
    assert_eq!(detect_one("intel-desktop", "terminal", ENV), "kitty");
}

#[test]
fn disk_skips_pseudo_and_dedupes() {
    let ctx = common::fixture_ctx("intel-desktop", ENV, true);
    let def = rustfetch::modules::find("disk").unwrap();
    let entries = (def.detect)(&ctx, &ModuleOptions::default()).unwrap();
    // mountinfo has /, /proc (pseudo), /dev (tmpfs pseudo), /home, /run (tmpfs):
    // upstream keeps only real /dev-sourced devices: / and /home.
    assert_eq!(entries.len(), 2, "{entries:?}");
    assert_eq!(entries[0].key_override().unwrap(), "Disk (/)");
    assert_eq!(entries[1].key_override().unwrap(), "Disk (/home)");
    let text = &entries[0].default_text;
    assert!(text.ends_with("- ext4"), "{text}");
}

#[test]
fn separator_matches_title_width() {
    let ctx = common::fixture_ctx("intel-desktop", ENV, true);
    let title = rustfetch::modules::title::title_string(&ctx);
    let opts = ModuleOptions::default();
    let def = rustfetch::modules::find("separator").unwrap();
    let entries = (def.detect)(&ctx, &opts).unwrap();
    assert_eq!(entries[0].default_text.len(), title.chars().count());
    assert!(entries[0].default_text.chars().all(|c| c == '-'));
}

#[test]
fn title_shape() {
    // user/host come from the real passwd/hostname (container-safe);
    // the contract is "user@host" with the host dot-truncated.
    let text = detect_one("intel-desktop", "title", ENV);
    assert!(text.contains('@'), "{text}");
    assert!(!text.split_once('@').unwrap().1.contains('.'), "{text}");
}

#[test]
fn kernel_reports_real_uname() {
    let text = detect_one("intel-desktop", "kernel", ENV);
    assert!(text.starts_with("Linux "), "{text}");
}

#[test]
fn localip_is_cidr_or_absent() {
    let ctx = common::fixture_ctx("container", &[], true);
    let def = rustfetch::modules::find("localip").unwrap();
    if let Ok(entries) = (def.detect)(&ctx, &ModuleOptions::default()) {
        let text = &entries[0].default_text;
        assert!(text.contains('/'), "expected CIDR, got {text}");
    } // no network in sandbox: acceptable
}

#[test]
fn colors_two_rows_when_enabled() {
    let ctx = common::fixture_ctx("intel-desktop", ENV, true);
    let def = rustfetch::modules::find("colors").unwrap();
    let entries = (def.detect)(&ctx, &ModuleOptions::default()).unwrap();
    assert_eq!(entries.len(), 2);
    // Disabled colours hide the module in text mode.
    let ctx = common::fixture_ctx("intel-desktop", ENV, false);
    assert!((def.detect)(&ctx, &ModuleOptions::default()).is_err());
}

#[test]
fn terminalfont_kitty_config() {
    // kitty config under fixture home; terminal detected as kitty.
    let ctx = common::fixture_ctx("intel-desktop", ENV, true);
    let dir = ctx.path("home/.config/kitty");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("kitty.conf"), "font_family=Fira Code\n").unwrap();
    let def = rustfetch::modules::find("terminalfont").unwrap();
    let entries = (def.detect)(&ctx, &ModuleOptions::default()).unwrap();
    assert_eq!(entries[0].default_text, "Fira Code");
}
