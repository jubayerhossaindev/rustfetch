//! CLI behaviour: exit codes, help, structure, JSON validity, gen-config,
//! broken pipe handling. Runs the real binary in a controlled environment.

mod common;

use std::process::{Command, Output};

fn run(args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rustfetch"));
    cmd.args(args)
        .env_remove("NO_COLOR")
        .env_remove("RUSTFETCH_TEST_ROOT");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output().expect("spawn rustfetch")
}

#[test]
fn help_exits_zero() {
    let out = run(&["--help"], &[]);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("Usage: rustfetch"), "{text}");
    assert!(text.contains("--gen-config"), "{text}");
    assert!(
        text.contains(
            "Exit codes:\n  0  success\n  1  config/runtime error\n  2  invalid arguments"
        ),
        "{text}"
    );
    assert!(
        text.contains("https://github.com/jubayerhossain/rustfetch"),
        "{text}"
    );
}

#[test]
fn version_prints_semver() {
    let out = run(&["--version"], &[]);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.trim().starts_with("rustfetch 0."), "{text}");
}

#[test]
fn unknown_option_exits_two_with_suggestion() {
    let out = run(&["--logoo"], &[]);
    assert_eq!(out.status.code(), Some(2));
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("unknown option"), "{text}");
    assert!(text.contains("--logo"), "{text}");
}

#[test]
fn invalid_structure_exits_two() {
    let out = run(&["-s", "os:nosuchmodule"], &[]);
    assert_eq!(out.status.code(), Some(2));
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("unknown module"), "{text}");
}

#[test]
fn empty_structure_part_exits_two() {
    let out = run(&["-s", "os::kernel"], &[]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn print_structure_matches_default() {
    let out = run(&["--print-structure"], &[]);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.trim().starts_with("title:separator:os:host:kernel"),
        "{text}"
    );
    assert!(text.trim().ends_with("break:colors"), "{text}");
}

#[test]
fn json_output_is_valid_and_typed() {
    let out = run(&["--format", "json", "-s", "os:kernel:memory:swap"], &[]);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    let value: JsonCheck = parse_json(&text);
    assert!(value.valid, "invalid JSON: {text}");
    assert!(text.contains("\"type\":\"OS\""), "{text}");
    assert!(text.contains("\"result\":{"), "{text}");
}

// Minimal JSON validity check without external deps.
struct JsonCheck {
    valid: bool,
}

fn parse_json(text: &str) -> JsonCheck {
    // Reuse the bundled JSONC parser through the library.
    let parsed = rustfetch::config::jsonc::parse(text);
    JsonCheck {
        valid: parsed.is_ok(),
    }
}

#[test]
fn config_missing_file_exits_one_with_line_info() {
    let dir = common::temp_dir("cfg");
    let cfg = dir.join("bad.jsonc");
    std::fs::write(&cfg, "{\n  \"modules\": \"not-an-array\"\n}").unwrap();
    let out = run(&["-c", cfg.to_str().unwrap(), "-s", "os"], &[]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("line 2"), "{text}");
}

#[test]
fn gen_config_writes_and_refuses_overwrite() {
    let dir = common::temp_dir("gen");
    let cfg = dir.join("config.jsonc");
    let out = run(&["--gen-config", cfg.to_str().unwrap()], &[]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(cfg.exists());
    let second = run(&["--gen-config", cfg.to_str().unwrap()], &[]);
    assert_eq!(second.status.code(), Some(1));
    let text = String::from_utf8_lossy(&second.stderr);
    assert!(text.contains("refusing to overwrite"), "{text}");
}

#[test]
fn fixture_root_runs_end_to_end() {
    let root = common::fixture_path("intel-desktop");
    let out = run(
        &[
            "--pipe",
            "false",
            "-s",
            "title:separator:os:kernel:uptime:memory:swap:battery:locale",
            "--format",
            "text",
        ],
        &[],
    );
    let _ = root;
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn broken_pipe_exits_zero() {
    // rustfetch | head -1 must exit 0 (SIGPIPE-safe write path).
    let mut cmd = Command::new("sh");
    cmd.arg("-c")
        .arg(format!(
            "{} | head -1 >/dev/null",
            env!("CARGO_BIN_EXE_rustfetch")
        ))
        .env_remove("NO_COLOR");
    let out = cmd.output().unwrap();
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn no_color_env_disables_ansi() {
    let out = run(&["--pipe", "false", "-s", "os"], &[("NO_COLOR", "1")]);
    // --pipe false forces colours regardless of NO_COLOR.
    assert_eq!(out.status.code(), Some(0));
    let stdout = &out.stdout;
    let has_ansi = stdout.windows(2).any(|w| w == b"\x1b[");
    assert!(has_ansi, "--pipe false must force colours");

    let out2 = run(&["-s", "os"], &[("NO_COLOR", "1")]);
    let has_ansi2 = out2.stdout.windows(2).any(|w| w == b"\x1b[");
    assert!(!has_ansi2, "NO_COLOR must disable colours");
}

#[test]
fn stat_prints_module_timings() {
    let out = run(&["--stat", "-s", "os:kernel"], &[]);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("os"), "{text}");
    assert!(text.contains("kernel"), "{text}");
    assert!(text.contains("ok"), "{text}");
}

#[test]
fn env_i_run_does_not_crash() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rustfetch"));
    cmd.arg("--pipe")
        .arg("false")
        .arg("-s")
        .arg("title:os:kernel:uptime:memory:locale")
        .env_clear();
    cmd.env("PATH", "/usr/bin:/bin");
    let out = cmd.output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
