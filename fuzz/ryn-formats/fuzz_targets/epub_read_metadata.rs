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
    // EPUB and OEB take the same reader; the format only selects it.
    let _ = ryn_formats::read_metadata(&path, ryn_api::Format::Epub);
});
