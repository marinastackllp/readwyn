#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 2 {
        return;
    }
    let flags = u16::from_be_bytes([data[0], data[1]]);
    let record = &data[2..];
    if let Some(size) = ryn_formats::trailing_entries_size(record, flags) {
        assert!(
            size <= record.len(),
            "the trailing entries exceed the record"
        );
    }
});
