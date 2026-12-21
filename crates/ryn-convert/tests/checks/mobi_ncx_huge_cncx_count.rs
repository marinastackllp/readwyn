// Regression of the fuzz target `mobi_read_ncx` (`docs/fuzzing.md`, "Fuzzing"): the input
// `mobi_read_ncx-timeout-04d2eeb4cc01` is a MOBI 6 book of 646 KB. The header record of
// its NCX index (record 74) gives a count of 4,294,967,295 CNCX records at offset 52.
// The index reader tried each record of that count, so one read of the NCX took more
// than 10 s. The time is linear in the count of the header, not super-linear in the file.
// The reader must stop at the end of the book (`docs/security.md`).

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_convert::fuzz_api::{MobiPdb, MobiSection, mobi_read_ncx};

/// The fuzz input, a private file (`ryn_test_rules::private`): a changed copy of a book.
const FIXTURE: &str = "crates/ryn-convert/tests/fixtures/fuzz/mobi_read_ncx-timeout-04d2eeb4cc01";

/// Runs the steps of the fuzz target: the full name and the NCX index of each book of
/// the Palm database. Gives the count of NCX entries of each book, or `None` for an
/// error.
fn read_like_the_fuzz_target(data: &[u8]) -> Vec<Option<usize>> {
    let Ok(pdb) = MobiPdb::parse(data) else {
        return Vec::new();
    };
    let boundary = pdb.boundary();
    let mut books = vec![(0, boundary.unwrap_or(pdb.record_count()))];
    if let Some(b) = boundary {
        books.push((b + 1, pdb.record_count()));
    }
    let mut out = Vec::new();
    for (base, end) in books {
        let Ok(section) = MobiSection::new(&pdb, base, end) else {
            continue;
        };
        let _ = section.full_name();
        out.push(mobi_read_ncx(&section).ok().map(|entries| entries.len()));
    }
    out
}

#[test]
fn fuzz_crash_mobi_read_ncx_of_a_huge_cncx_count_ends_in_time() {
    let Some(fixture) = ryn_test_rules::private::file(FIXTURE) else {
        return;
    };
    let data = std::fs::read(fixture).expect("the fuzz fixture of mobi_read_ncx");
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(read_like_the_fuzz_target(&data));
    });
    // A reader that stops at the end of the book takes well under a second; the loop over
    // the count of the header takes many seconds in a test build.
    match receiver.recv_timeout(Duration::from_secs(5)) {
        Ok(books) => assert_eq!(books.len(), 1, "the file is one MOBI 6 book: {books:?}"),
        Err(mpsc::RecvTimeoutError::Timeout) => {
            panic!("the NCX of the fuzz input was not read in 5 s")
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("the reader thread ended without a result (a panic)")
        }
    }
}
