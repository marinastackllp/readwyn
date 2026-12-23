#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let path = std::env::temp_dir().join(format!(
        "ryn-fuzz-{}-epub_read_metadata.epub",
        std::process::id()
    ));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    let _ = ryn_formats::read_metadata(&path, ryn_api::Format::Epub);
});
