#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_api::Format;
use ryn_formats::comic;

fuzz_target!(|data: &[u8]| {
    let path = std::env::temp_dir().join(format!("ryn-fuzz-{}-comic_scan.cbz", std::process::id()));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    // Each reader checks its own magic bytes, so every format gets the same bytes: the
    // seeds of all three formats work without a selector byte.
    for format in [Format::Cbz, Format::Cb7, Format::Cbt] {
        if let Ok(scan) = comic::scan(&path, format) {
            let _ = comic::metadata(&scan);
        }
    }
});
