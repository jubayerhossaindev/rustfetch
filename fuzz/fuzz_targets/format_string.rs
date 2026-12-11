#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let fmt = String::from_utf8_lossy(data).into_owned();
    let fields: Vec<(&'static str, rustfetch::types::Value)> = vec![
        ("name", rustfetch::types::Value::Str("x".into())),
        ("n", rustfetch::types::Value::Int(-1)),
    ];
    let mut warnings = Vec::new();
    let _ = rustfetch::format::render(&fmt, &fields, &mut warnings);
});
