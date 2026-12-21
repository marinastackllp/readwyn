#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = ryn_convert::fuzz_api::opf_classify(data);
});
