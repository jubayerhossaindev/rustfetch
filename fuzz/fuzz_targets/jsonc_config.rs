#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data).into_owned();
    if let Ok(parsed) = rustfetch::config::jsonc::parse(&text) {
        // Validation must never panic on any parseable input.
        let _ = rustfetch::config::schema::validate(&parsed.root);
    }
});
