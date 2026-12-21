#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::fuzz_api::pdf_font_decode_text_string;

fuzz_target!(|data: &[u8]| {
    let _ = pdf_font_decode_text_string(data);
});
