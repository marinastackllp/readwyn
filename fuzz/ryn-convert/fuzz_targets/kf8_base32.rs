#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::kf8_base32;

// Input: the number of a `kindle:` URI of a KF8 book (base 32, digits 0-9A-V).
fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let _ = kf8_base32(text);
});
