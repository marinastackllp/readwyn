#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kindle::krds;

fuzz_target!(|data: &[u8]| {
    let Some(entries) = krds::parse(data) else {
        return;
    };
    if let Some((position, _)) = krds::last_read(&entries) {
        let _ = krds::byte_offset(&position);
    }
    for annotation in krds::annotations(&entries) {
        let _ = krds::byte_offset(&annotation.start);
        let _ = krds::byte_offset(&annotation.end);
    }
});
