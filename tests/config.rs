//! Config layer: JSONC parser behaviour, schema validation errors with
//! path/line/column, loader semantics.

mod common;

use rustfetch::config::jsonc;
use rustfetch::context::Context;
use std::collections::HashMap;
use std::ffi::OsString;

#[test]
fn jsonc_accepts_comments_trailing_commas_bom() {
    let src = "\u{feff}{\n  // comment\n  \"a\": [1, 2,],\n  /* block */ \"b\": \"x\",\n}";
    let parsed = jsonc::parse(src).unwrap();
    assert!(parsed.warnings.is_empty());
}

#[test]
fn jsonc_error_has_line_and_column() {
    let err = jsonc::parse("{\n  \"a\": tru\n}").unwrap_err();
    assert_eq!(err.line, 2);
    assert!(err.column >= 8, "{}", err.column);
}

#[test]
fn jsonc_rejects_control_chars_and_bad_escapes() {
    assert!(jsonc::parse("\"a\u{1}b\"").is_err());
    assert!(jsonc::parse("\"\\u12zz\"").is_err());
    assert!(jsonc::parse("\"unpaired \\ud800\"").is_err());
}

#[test]
fn jsonc_depth_and_size_limits() {
    let deep = "[".repeat(100) + &"]".repeat(100);
    assert!(jsonc::parse(&deep).is_err());
    let wide = format!("\"{}\"", "a".repeat(2000));
    assert!(jsonc::parse(&wide).is_ok()); // within limits
}

#[test]
fn duplicate_keys_report_warning() {
    let parsed = jsonc::parse("{\"a\": 1, \"a\": 2}").unwrap();
    assert_eq!(parsed.warnings.len(), 1);
}

#[test]
fn schema_rejects_unknown_keys_with_path() {
    let parsed = jsonc::parse("{\"nope\": true}").unwrap();
    let err = rustfetch::config::schema::validate(&parsed.root).unwrap_err();
    assert_eq!(err.path, "$.nope");
    assert!(
        err.message.contains("unknown config key"),
        "{}",
        err.message
    );
}

#[test]
fn schema_rejects_unknown_module_and_bad_colour() {
    let parsed = jsonc::parse("{\"modules\": [\"nosuch\"]}").unwrap();
    let err = rustfetch::config::schema::validate(&parsed.root).unwrap_err();
    assert!(err.path.starts_with("$.modules[0]"), "{}", err.path);

    let parsed = jsonc::parse("{\"display\": {\"color\": {\"keys\": \"chartreuse\"}}}").unwrap();
    let err = rustfetch::config::schema::validate(&parsed.root).unwrap_err();
    assert!(err.message.contains("invalid colour"), "{}", err.message);
}

#[test]
fn schema_accepts_full_example() {
    let parsed = jsonc::parse(rustfetch::config::EXAMPLE_CONFIG).unwrap();
    rustfetch::config::schema::validate(&parsed.root).unwrap();
}

#[test]
fn loader_reads_config_from_env_paths() {
    let dir = common::temp_dir("load");
    let cfg_dir = dir.join("rustfetch");
    std::fs::create_dir_all(&cfg_dir).unwrap();
    std::fs::write(
        cfg_dir.join("config.jsonc"),
        "{\"modules\": [\"os\", \"kernel\"]}",
    )
    .unwrap();

    let mut env: HashMap<OsString, OsString> = HashMap::new();
    env.insert("XDG_CONFIG_HOME".into(), dir.clone().into());
    let ctx = Context::with_env(dir, env, true);
    let cfg = rustfetch::config::load(&ctx, &rustfetch::cli::ConfigOpt::Default).unwrap();
    assert_eq!(cfg.modules.len(), 2);
    assert_eq!(cfg.modules[0].kind, "os");
}

#[test]
fn config_none_ignores_existing_file() {
    let dir = common::temp_dir("none");
    let cfg_dir = dir.join("rustfetch");
    std::fs::create_dir_all(&cfg_dir).unwrap();
    std::fs::write(cfg_dir.join("config.jsonc"), "{\"modules\": [\"os\"]}").unwrap();
    let mut env: HashMap<OsString, OsString> = HashMap::new();
    env.insert("XDG_CONFIG_HOME".into(), dir.clone().into());
    let ctx = Context::with_env(dir, env, true);
    let cfg = rustfetch::config::load(&ctx, &rustfetch::cli::ConfigOpt::None).unwrap();
    assert!(cfg.modules.is_empty());
}
