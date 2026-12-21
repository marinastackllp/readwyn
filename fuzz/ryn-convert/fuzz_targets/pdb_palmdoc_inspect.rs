#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::SourceKind;

fuzz_target!(|data: &[u8]| {
    if !matches!(ryn_convert::classify(data), Ok(SourceKind::PalmDoc)) {
        return;
    }
    let _ = ryn_convert::inspect::original(data);
});
