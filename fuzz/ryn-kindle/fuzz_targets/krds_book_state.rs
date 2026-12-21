#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use ryn_kindle::krds;

/// A real MOBI book, so that the annotations of the KRDS input reach its text. The book is
/// a private file (`ryn_test_rules::private`). The first input reads it. Without the
/// private files, the target exits with the cause.
static BOOK: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let path = ryn_test_rules::private::tool_file("corpus/mobi4/little-lord-fauntleroy-mr9149.prc");
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
});

// Input: the bytes of a KRDS file. The target writes them as the first file (`.mbs`) and
// as the second file (`.mbp1`) in the `.sdr` folder of a real MOBI book, and reads the
// reading state of the book. The files are overwritten on each run and never deleted.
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
