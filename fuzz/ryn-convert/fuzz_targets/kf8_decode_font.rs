#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::kf8_decode_font;

fuzz_target!(|data: &[u8]| {
    let mut record = b"FONT".to_vec();
    record.extend_from_slice(data);
    let _ = kf8_decode_font(&record);
});
