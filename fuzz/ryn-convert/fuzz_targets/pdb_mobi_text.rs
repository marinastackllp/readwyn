#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = ryn_convert::mobi_facts(data);
    if let Ok(text) = ryn_convert::mobi_text(data) {
        let _ = text.decode(&text.text);
    }
});
