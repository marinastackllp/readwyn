#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_dict::parse::normalize;

fuzz_target!(|data: &[u8]| {
    let term = String::from_utf8_lossy(data);
    let _ = normalize(&term);
});
