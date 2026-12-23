#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if !ryn_convert::pdf::is_pdf(data) {
        return;
    }
    let _ = ryn_convert::convert(data);
});
