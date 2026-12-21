#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kindle::header;

fuzz_target!(|data: &[u8]| {
    let path = std::env::temp_dir().join(format!(
        "ryn-fuzz-{}-krds_read_header.mobi",
        std::process::id()
    ));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    let _ = header::read_header(&path);
});
