#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let decoded = ryn_parse::percent::decode(text);
    assert!(
        decoded.len() <= text.len(),
        "percent::decode({text:?}) gave {decoded:?}"
    );
});
