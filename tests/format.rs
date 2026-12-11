//! Format engine edge cases (additional to the unit tests inside format.rs).

mod common;

use rustfetch::format::render;
use rustfetch::types::Value;

fn fields() -> Vec<(&'static str, Value)> {
    vec![
        ("name", Value::Str("Test CPU".into())),
        ("cores", Value::Int(8)),
        ("empty", Value::Str(String::new())),
        ("missing", Value::Null),
        ("flags", Value::List(vec!["a".into(), "b".into()])),
    ]
}

#[test]
fn empty_string_value_is_present_but_renders_nothing() {
    let mut w = Vec::new();
    assert_eq!(render("[{empty}]", &fields(), &mut w), "[]");
    assert!(w.is_empty());
}

#[test]
fn null_value_is_absent() {
    let mut w = Vec::new();
    assert_eq!(render("{/missing}absent{/}", &fields(), &mut w), "absent");
    assert_eq!(render("{?missing}no{/}", &fields(), &mut w), "");
}

#[test]
fn nested_conditionals() {
    let mut w = Vec::new();
    let f = vec![
        ("a", Value::Int(1)),
        ("b", Value::Int(2)),
        ("c", Value::Null),
    ];
    assert_eq!(render("{?a}A{?b}B{?c}C{?}{?}{?}", &f, &mut w), "AB");
}

#[test]
fn list_value_joins_with_comma() {
    let mut w = Vec::new();
    assert_eq!(render("{flags}", &fields(), &mut w), "a, b");
}

#[test]
fn brace_escapes_both_directions() {
    let mut w = Vec::new();
    assert_eq!(render("{{name}}", &fields(), &mut w), "{name}");
    assert_eq!(render("a}}b", &fields(), &mut w), "a}b");
}

#[test]
fn output_is_never_reexpanded() {
    let mut w = Vec::new();
    let f = vec![("v", Value::Str("{cores}".into()))];
    assert_eq!(render("{v}", &f, &mut w), "{cores}");
}
