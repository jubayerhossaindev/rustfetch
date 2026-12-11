//! Security tests: escape injection, bounded reads, hostile inputs,
//! non-UTF-8 handling. Every detector must fail safe, never hang or leak.

mod common;

use rustfetch::context::Context;
use rustfetch::modules::ModuleOptions;
use rustfetch::types::Value;
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::Duration;

fn ctx_at(scenario: &str) -> Context {
    common::fixture_ctx(scenario, &[], true)
}

fn with_deadline<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, &'static str> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(5))
        .map_err(|_| "detector hung")
}

#[test]
fn os_release_escape_sequences_are_sanitized() {
    let ctx = ctx_at("escape-eval");
    let def = rustfetch::modules::find("os").unwrap();
    let entries = with_deadline(move || (def.detect)(&ctx, &ModuleOptions::default()))
        .unwrap()
        .unwrap();
    let text = &entries[0].default_text;
    assert!(!text.contains('\x1b'), "ESC leaked: {text:?}");
    assert!(text.contains("BadName"), "{text:?}");
    // JSON side must also be escaped.
    let json = rustfetch::render::json::fields_to_json(&entries[0].fields);
    assert!(json.contains("\\u001b") || !json.contains('\x1b'), "{json}");
}

#[test]
fn huge_config_file_is_rejected_not_loaded() {
    let dir = common::temp_dir("hugecfg");
    let cfg = dir.join("rustfetch");
    std::fs::create_dir_all(&cfg).unwrap();
    let big = format!("{{\"a\": \"{}\"}}", "x".repeat(2 * 1024 * 1024));
    std::fs::write(cfg.join("config.jsonc"), big).unwrap();
    let mut env: HashMap<std::ffi::OsString, std::ffi::OsString> = HashMap::new();
    env.insert("XDG_CONFIG_HOME".into(), dir.clone().into());
    let ctx = Context::with_env(dir, env, true);
    let err = rustfetch::config::load(&ctx, &rustfetch::cli::ConfigOpt::Default).unwrap_err();
    assert!(err.to_string().contains("exceeds"), "{err}");
}

#[test]
fn oversized_logo_is_rejected() {
    let dir = common::temp_dir("hugelogo");
    let file = dir.join("logo.txt");
    std::fs::write(&file, vec![b'x'; 200 * 1024]).unwrap();
    let err = rustfetch::logo::builtin::load_user_logo(&file).unwrap_err();
    assert!(err.to_string().contains("exceeds"), "{err}");
}

#[test]
fn fifo_in_place_of_os_release_is_refused_without_hang() {
    let dir = common::temp_dir("fifo");
    let etc = dir.join("etc");
    std::fs::create_dir_all(&etc).unwrap();
    let fifo = etc.join("os-release");
    let rc = unsafe {
        libc::mkfifo(
            fifo.as_os_str().as_encoded_bytes().as_ptr() as *const libc::c_char,
            0o644,
        )
    };
    if rc != 0 {
        return; // sandbox without mkfifo support
    }
    let ctx = Context::with_env(dir, HashMap::new(), true);
    let def = rustfetch::modules::find("os").unwrap();
    let result = with_deadline(move || (def.detect)(&ctx, &ModuleOptions::default()));
    std::fs::remove_file(&fifo).ok();
    // Must return an error (not regular file), never block on open().
    assert!(result.is_ok(), "detector hung on FIFO");
    assert!(result.unwrap().is_err());
}

#[test]
fn non_utf8_values_become_replacement_chars() {
    let dir = common::temp_dir("nonutf8");
    std::fs::create_dir_all(dir.join("etc")).unwrap();
    // 0xFF is invalid UTF-8; lossy conversion must keep the tool alive.
    std::fs::write(
        dir.join("etc/os-release"),
        b"NAME=\"Bad\xFFName\"\nID=bad\n",
    )
    .unwrap();
    let ctx = Context::with_env(dir, HashMap::new(), true);
    let def = rustfetch::modules::find("os").unwrap();
    let entries = (def.detect)(&ctx, &ModuleOptions::default()).unwrap();
    assert!(
        entries[0].default_text.contains("Bad\u{fffd}Name"),
        "{}",
        entries[0].default_text
    );
}

#[test]
fn memory_arc_values_are_clamped() {
    assert_eq!(
        rustfetch::modules::memory::arc_bytes("size 100\nc_min 500\n"),
        0
    );
}

#[test]
fn json_escaping_covers_control_chars() {
    use rustfetch::render::json::escape_json;
    let s = escape_json("a\u{1}\u{7f}\"\\");
    assert!(s.contains("\\u0001"));
    assert!(s.contains("\\\""));
    assert!(s.contains("\\\\"));
}

#[test]
fn sanitized_env_locale() {
    let mut env: HashMap<std::ffi::OsString, std::ffi::OsString> = HashMap::new();
    env.insert("LC_ALL".into(), "en_US\x1b[31m.evil".into());
    let ctx = Context::with_env(common::fixture_path("container"), env, true);
    let def = rustfetch::modules::find("locale").unwrap();
    let entries = (def.detect)(&ctx, &ModuleOptions::default()).unwrap();
    assert!(
        !entries[0].default_text.contains('\x1b'),
        "{}",
        entries[0].default_text
    );
}

#[test]
fn package_count_is_trustworthy() {
    // dpkg status half-written: only complete installed stanzas count.
    let text = "Package: a\nStatus: install ok installed\nPackage: b\nStatus: install ok half\n";
    assert_eq!(rustfetch::modules::packages::count_dpkg(text), 1);
    assert_eq!(rustfetch::modules::packages::count_dpkg(""), 0);
    assert_eq!(
        rustfetch::modules::packages::count_apk("P:one\nP:two\nN:x\n"),
        2
    );
}

#[test]
fn value_json_never_panics_on_any_input() {
    let values = vec![
        Value::Str("\x00\x1b\u{1f600}".into()),
        Value::Int(i64::MIN),
        Value::Float(f64::NAN),
        Value::Float(f64::INFINITY),
        Value::List(vec![String::new()]),
        Value::Null,
    ];
    for v in values {
        let _ = rustfetch::render::json::value_to_json(&v);
    }
}
