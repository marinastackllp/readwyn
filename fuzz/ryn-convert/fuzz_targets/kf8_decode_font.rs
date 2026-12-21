#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::kf8_decode_font;

// Input: a FONT record of a KF8 book without its first 4 bytes. The target puts "FONT"
// before the input, so the fuzzer spends its time on the header fields, the XOR key, and
// the zlib data.
fuzz_target!(|data: &[u8]| {
    let mut record = b"FONT".to_vec();
    record.extend_from_slice(data);
    let _ = kf8_decode_font(&record);
});
