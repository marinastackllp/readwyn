#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(out) = ryn_kindle::mbp::set_last_read(data, 0x0001_2345, 1_790_000_000) {
        assert_eq!(out.len(), data.len());
    }
});
