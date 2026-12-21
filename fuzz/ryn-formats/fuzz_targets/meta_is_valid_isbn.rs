#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let _ = ryn_formats::fuzz_api::meta_is_valid_isbn(&text);
    // The callers give it the output of `normalize_isbn`.
    if let Some(isbn) = ryn_formats::normalize_isbn(&text) {
        let _ = ryn_formats::fuzz_api::meta_is_valid_isbn(&isbn);
    }
});
