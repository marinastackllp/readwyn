#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{Index, Pdb, Section};

// Input: a Palm database (a real MOBI or AZW3 file). Each record that starts with "INDX"
// is read as the header record of an index, and each tag value of each entry is looked
// up as a CNCX string.
fuzz_target!(|data: &[u8]| {
    let Ok(pdb) = Pdb::parse(data) else {
        return;
    };
    let Ok(section) = Section::new(&pdb, 0, pdb.record_count()) else {
        return;
    };
    let mut tried = 0;
    for i in 0..pdb.record_count() {
        if !pdb.record(i).is_some_and(|r| r.starts_with(b"INDX")) {
            continue;
        }
        tried += 1;
        if tried > 16 {
            break;
        }
        let Ok(index) = Index::read(&section, i as u32) else {
            continue;
        };
        for entry in index.entries.iter().take(512) {
            let _ = entry.name_text();
            for (&tag, values) in &entry.tags {
                let _ = entry.tag(tag);
                for &value in values.iter().take(16) {
                    let _ = index.cncx(value);
                }
            }
        }
    }
});
