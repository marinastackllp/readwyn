#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else {
        return;
    };
    let css = String::from_utf8_lossy(rest);
    let keep = |url: &str| ((url.len() as u8) ^ mode) & 1 == 0;
    let _ = ryn_convert::fuzz_api::css_clean_with(&css, &keep);
});
