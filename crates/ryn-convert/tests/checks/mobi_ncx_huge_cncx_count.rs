use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_convert::fuzz_api::{MobiPdb, MobiSection, mobi_read_ncx};

const FIXTURE: &str = "crates/ryn-convert/tests/fixtures/fuzz/mobi_read_ncx-timeout-04d2eeb4cc01";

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
