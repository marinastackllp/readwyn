#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kindle::krds;

fuzz_target!(|data: &[u8]| {
    let position = String::from_utf8_lossy(data);
    let _ = krds::byte_offset(&position);
});
