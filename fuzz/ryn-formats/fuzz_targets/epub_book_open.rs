#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::Epub;

/// The most entries that one run reads, so that a run stays short.
const MAX_READS: usize = 32;

fuzz_target!(|data: &[u8]| {
    let path = std::env::temp_dir().join(format!(
        "ryn-fuzz-{}-epub_book_open.epub",
        std::process::id()
    ));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    let _ = ryn_formats::epub_version(&path);
    let Ok(mut book) = Epub::open(&path) else {
        return;
    };
    let _ = book.package_version();
    let mut names: Vec<String> = Vec::new();
    names.extend(book.nav_document());
    names.extend(book.ncx_document());
    names.extend(book.spine_documents());
    names.extend(book.html_documents());
    for name in names.iter().take(MAX_READS) {
        let _ = book.read_entry(name);
        // A name that differs only in ASCII case takes the slow lookup.
        let _ = book.read_entry(&name.to_ascii_uppercase());
    }
});
