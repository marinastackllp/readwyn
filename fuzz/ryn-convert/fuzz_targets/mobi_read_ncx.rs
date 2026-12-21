#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{MobiPdb, MobiSection, mobi_read_ncx};

// A timeout input of this target did not minimize. Its regression test is
// crates/ryn-convert/tests/checks/mobi_ncx_huge_cncx_count.rs.

// A combo file has two books: the records before the `BOUNDARY` record, and the records
// after it.
fuzz_target!(|data: &[u8]| {
    let Ok(pdb) = MobiPdb::parse(data) else {
        return;
    };
    let boundary = pdb.boundary();
    let mut books = vec![(0, boundary.unwrap_or(pdb.record_count()))];
    if let Some(b) = boundary {
        books.push((b + 1, pdb.record_count()));
    }
    for (base, end) in books {
        let Ok(section) = MobiSection::new(&pdb, base, end) else {
            continue;
        };
        let _ = section.full_name();
        let _ = mobi_read_ncx(&section);
    }
});
