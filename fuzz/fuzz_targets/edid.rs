#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = rustfetch::modules::display::edid_name(data);
    let _ = rustfetch::modules::display::edid_size(data);
});
