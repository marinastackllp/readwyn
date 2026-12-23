#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let css = String::from_utf8_lossy(data);
    let _ = ryn_convert::fuzz_api::css_clean(&css);
});
