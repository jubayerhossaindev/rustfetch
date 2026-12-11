//! Shared helpers for the integration tests.

#![allow(dead_code)]

use rustfetch::context::Context;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub fn fixture_path(scenario: &str) -> PathBuf {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("tests");
    p.push("fixtures");
    p.push(scenario);
    p
}

pub fn fixture_ctx(scenario: &str, env: &[(&str, &str)], colors: bool) -> Context {
    let mut map: HashMap<OsString, OsString> = HashMap::new();
    let root = fixture_path(scenario);
    map.insert("HOME".into(), root.join("home").into_os_string());
    for (k, v) in env {
        map.insert((*k).into(), (*v).into());
    }
    Context::with_env(root, map, colors)
}

pub fn detect_one(scenario: &str, name: &str, env: &[(&str, &str)]) -> String {
    let ctx = fixture_ctx(scenario, env, true);
    let def = rustfetch::modules::find(name).unwrap();
    let opts = rustfetch::modules::ModuleOptions::default();
    match (def.detect)(&ctx, &opts) {
        Ok(entries) if entries.is_empty() => String::new(),
        Ok(entries) => entries[0].default_text.clone(),
        Err(e) => format!("<error: {e}>"),
    }
}

pub fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rustfetch-it-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn exists(p: &Path) -> bool {
    p.exists()
}
