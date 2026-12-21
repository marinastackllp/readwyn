#![no_main]

use libfuzzer_sys::fuzz_target;

// Only input that `is_pdf` accepts goes in, so that the other converters of the crate do
// not take the time of this target. `convert` catches a panic of its worker thread, but
// the panic hook of libfuzzer-sys aborts first, so a panic still shows as a crash.
fuzz_target!(|data: &[u8]| {
    if !ryn_convert::pdf::is_pdf(data) {
        return;
    }
    let _ = ryn_convert::convert(data);
});
