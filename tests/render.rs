//! Rendering: layout merge, colour rules, width calculation, JSON quirks.

mod common;

use rustfetch::logo::{PreparedLogo, builtin};
use rustfetch::modules::{ModuleDef, ModuleOptions, ModuleOutcome};
use rustfetch::render::layout::{RenderOptions, render_json, render_text};
use rustfetch::render::width::display_width;
use rustfetch::types::{Entry, ModuleError, Value};
use std::io::Write;

fn fake_def(name: &'static str, key: &'static str, json_list: bool) -> &'static ModuleDef {
    Box::leak(Box::new(ModuleDef {
        name,
        json_type: "Fake",
        default_key: key,
        slow: false,
        json_list,
        detect: |_c, _o| unimplemented!(),
    }))
}

fn outcome(def: &'static ModuleDef, entries: Vec<Entry>) -> ModuleOutcome {
    ModuleOutcome {
        def,
        options: ModuleOptions::default(),
        result: Ok(entries),
        duration_us: 42,
    }
}

fn opts(colors: bool) -> RenderOptions {
    RenderOptions {
        colors,
        separator: ": ".into(),
        key_color: None,
        title_color: None,
        width: Some(200),
    }
}

#[test]
fn display_width_rules() {
    assert_eq!(display_width("\x1b[31mred\x1b[0m"), 3);
    assert_eq!(display_width("日本"), 4);
    assert_eq!(display_width("e\u{301}"), 1);
}

#[test]
fn title_line_gets_title_colour_only() {
    let title = fake_def("title", "", false);
    let os = fake_def("os", "OS", false);
    let outcomes = vec![
        outcome(title, vec![Entry::new("dev@fixture-host")]),
        outcome(os, vec![Entry::new("Test")]),
    ];
    let mut buf: Vec<u8> = Vec::new();
    render_text(&outcomes, &PreparedLogo::none(), &[], &opts(true), &mut buf).unwrap();
    let text = String::from_utf8(buf).unwrap();
    assert!(text.contains("\x1b[32mdev@fixture-host\x1b[0m"), "{text:?}");
    assert!(text.contains("\x1b[34mOS\x1b[0m: Test"), "{text:?}");
}

#[test]
fn colors_off_means_no_ansi() {
    let os = fake_def("os", "OS", false);
    let outcomes = vec![outcome(os, vec![Entry::new("plain")])];
    let mut buf: Vec<u8> = Vec::new();
    render_text(
        &outcomes,
        &PreparedLogo::none(),
        &[],
        &opts(false),
        &mut buf,
    )
    .unwrap();
    let text = String::from_utf8(buf).unwrap();
    assert!(!text.contains('\x1b'), "{text:?}");
    assert!(text.contains("OS: plain"), "{text:?}");
}

#[test]
fn logo_merges_side_by_side_and_survives_short_info() {
    let os = fake_def("os", "OS", false);
    let outcomes = vec![outcome(os, vec![Entry::new("x")])];
    let logo = PreparedLogo::from_lines(vec!["AAAA".into(), "BB".into(), "CC".into()]);
    let palette = [
        "white", "white", "white", "white", "white", "white", "white", "white", "white",
    ];
    let colored = logo.colorize(&palette, &[], false);
    let mut buf: Vec<u8> = Vec::new();
    render_text(&outcomes, &logo, &colored, &opts(false), &mut buf).unwrap();
    let text = String::from_utf8(buf).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].starts_with("AAAA"), "{text:?}");
    assert!(lines[0].contains("OS: x"));
    assert!(lines[2].starts_with("CC"), "{text:?}");
}

#[test]
fn narrow_terminal_stacks_logo_above() {
    let os = fake_def("os", "OS", false);
    let outcomes = vec![outcome(os, vec![Entry::new("x")])];
    let logo = PreparedLogo::from_lines(vec!["AAAAAAAA".into()]);
    let colored = logo.colorize(
        &[
            "white", "white", "white", "white", "white", "white", "white", "white", "white",
        ],
        &[],
        false,
    );
    let mut narrow = opts(false);
    narrow.width = Some(20);
    let mut buf: Vec<u8> = Vec::new();
    render_text(&outcomes, &logo, &colored, &narrow, &mut buf).unwrap();
    let text = String::from_utf8(buf).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "AAAAAAAA");
    assert!(lines.iter().any(|l| l.contains("OS: x")));
    assert_eq!(lines.last().unwrap(), &"OS: x");
}

#[test]
fn errors_hidden_in_text() {
    let broken = fake_def("battery", "Battery", true);
    let err_outcome = ModuleOutcome {
        def: broken,
        options: ModuleOptions::default(),
        result: Err(ModuleError::NotAvailable("no battery".into())),
        duration_us: 1,
    };
    let mut buf: Vec<u8> = Vec::new();
    render_text(
        &[err_outcome],
        &PreparedLogo::none(),
        &[],
        &opts(false),
        &mut buf,
    )
    .unwrap();
    assert!(buf.is_empty());
}

#[test]
fn json_quirks_match_upstream() {
    // Swap "Disabled" -> result: [] via jsonEmpty marker.
    let swap = fake_def("swap", "Swap", false);
    let disabled = Entry::new("Disabled").key_arg("jsonEmpty", Value::Bool(true));
    let mut buf: Vec<u8> = Vec::new();
    render_json(&[outcome(swap, vec![disabled])], &mut buf).unwrap();
    assert_eq!(
        String::from_utf8(buf).unwrap().trim(),
        r#"[{"type":"Fake","result":[]}]"#
    );

    // Empty entries -> result: [] (battery absent).
    let battery = fake_def("battery", "Battery", true);
    let mut buf: Vec<u8> = Vec::new();
    render_json(&[outcome(battery, vec![])], &mut buf).unwrap();
    assert_eq!(
        String::from_utf8(buf).unwrap().trim(),
        r#"[{"type":"Fake","result":[]}]"#
    );

    // Scalar result field -> scalar JSON (locale).
    let locale = fake_def("locale", "Locale", false);
    let scalar = Entry::new("C").field("result", Value::Str("C".into()));
    let mut buf: Vec<u8> = Vec::new();
    render_json(&[outcome(locale, vec![scalar])], &mut buf).unwrap();
    assert_eq!(
        String::from_utf8(buf).unwrap().trim(),
        r#"[{"type":"Fake","result":"C"}]"#
    );

    // Errors -> error object.
    let mut buf: Vec<u8> = Vec::new();
    let err_outcome = ModuleOutcome {
        def: fake_def("de", "DE", false),
        options: ModuleOptions::default(),
        result: Err(ModuleError::NotAvailable("No DE".into())),
        duration_us: 1,
    };
    render_json(&[err_outcome], &mut buf).unwrap();
    assert_eq!(
        String::from_utf8(buf).unwrap().trim(),
        r#"[{"type":"Fake","error":"No DE"}]"#
    );

    // json_list modules always emit arrays.
    let disk = fake_def("disk", "Disk", true);
    let mut buf: Vec<u8> = Vec::new();
    render_json(
        &[outcome(
            disk,
            vec![Entry::new("x").field("a", Value::Int(1))],
        )],
        &mut buf,
    )
    .unwrap();
    assert_eq!(
        String::from_utf8(buf).unwrap().trim(),
        r#"[{"type":"Fake","result":[{"a":1}]}]"#
    );
}

#[test]
fn builtin_logos_all_load_and_colorize_with_optional_slots() {
    assert_eq!(builtin::LOGOS.len(), 63);
    for logo in builtin::LOGOS {
        assert!(!logo.art.is_empty(), "{} art is empty", logo.name);

        let prepared = PreparedLogo::from_lines(logo.art.lines().map(String::from).collect());
        let plain = prepared.colorize(&logo.palette, &[], false);
        let colored = prepared.colorize(&logo.palette, &[], true);

        assert_eq!(
            plain.len(),
            prepared.lines.len(),
            "{} plain line count",
            logo.name
        );
        assert_eq!(
            colored.len(),
            prepared.lines.len(),
            "{} colored line count",
            logo.name
        );
        for (source, rendered) in prepared.lines.iter().zip(&plain) {
            assert!(
                display_width(rendered) <= display_width(source),
                "{} plain rendering increased visible width",
                logo.name
            );
        }
        for (source, rendered) in prepared.lines.iter().zip(&colored) {
            assert!(
                display_width(rendered) <= display_width(source),
                "{} colored rendering increased visible width",
                logo.name
            );
        }
    }
}

#[test]
fn user_logo_strips_control_sequences() {
    use rustfetch::types::ModuleError;
    let dir = common::temp_dir("logo");
    let file = dir.join("logo.txt");
    std::fs::write(&file, "\x1b[31m$1evil\x1b[0m\nsecond$$line\n").unwrap();
    let lines = rustfetch::logo::builtin::load_user_logo(&file).unwrap();
    assert_eq!(lines[0], "$1evil");
    assert_eq!(lines[1], "second$$line");
    std::fs::write(&file, "\x1b[31m$1evil\x1b[0m\nsecond$$line\n\n\n").unwrap();
    let lines = rustfetch::logo::builtin::load_user_logo(&file).unwrap();
    assert_eq!(lines.len(), 2);
    // A FIFO (non-regular file) is refused.
    let fifo = dir.join("pipe");
    let rc = unsafe {
        libc::mkfifo(
            fifo.as_os_str().as_encoded_bytes().as_ptr() as *const libc::c_char,
            0o644,
        )
    };
    if rc == 0 {
        assert!(matches!(
            rustfetch::logo::builtin::load_user_logo(&fifo),
            Err(ModuleError::Io(_))
        ));
    }
    let _ = Write::flush(&mut std::io::sink());
}
