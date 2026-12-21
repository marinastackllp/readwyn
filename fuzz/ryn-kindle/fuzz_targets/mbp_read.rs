#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Some(mbp) = ryn_kindle::mbp::read(data) {
        for annotation in &mbp.annotations {
            assert!(!annotation.text.is_empty());
            if let Some(end) = annotation.end {
                assert!(end >= annotation.start);
            }
        }
    }
});
