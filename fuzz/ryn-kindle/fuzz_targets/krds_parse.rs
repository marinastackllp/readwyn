#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kindle::krds;

// Input: the bytes of a KRDS file (a first file `.mbs`/`.azw3f`/`.yjf` or a second file
// `.mbp1`/`.azw3r`/`.yjr`). The readers of the parsed entries run too.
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
