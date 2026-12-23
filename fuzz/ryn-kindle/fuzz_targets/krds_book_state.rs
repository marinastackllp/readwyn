#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use ryn_kindle::krds;

static BOOK: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let path = ryn_test_rules::private::tool_file("corpus/mobi4/little-lord-fauntleroy-mr9149.prc");
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
});

fuzz_target!(|data: &[u8]| {
    let dir = std::env::temp_dir().join(format!("ryn-fuzz-{}-krds_book_state", std::process::id()));
    let sdr = dir.join("book.sdr");
    if std::fs::create_dir_all(&sdr).is_err() {
        return;
    }
    let book = dir.join("book.mobi");
    if std::fs::write(&book, BOOK.as_slice()).is_err()
        || std::fs::write(sdr.join("book.mbs"), data).is_err()
        || std::fs::write(sdr.join("book.mbp1"), data).is_err()
    {
        return;
    }
    let _ = krds::book_state(&book, "documents/book.mobi");
});
