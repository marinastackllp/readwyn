#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{Pdb, Section, kf8_parts_for_inspection};

// Input: a Palm database (a real AZW3 or combo file). The KF8 book starts at record 0,
// or after the BOUNDARY record of a combo file. The target assembles the parts from the
// skeleton and fragment indexes and the FDST flows, reads the NCX and the guide, and puts
// an anchor at each target of the links.
fuzz_target!(|data: &[u8]| {
    let Ok(pdb) = Pdb::parse(data) else {
        return;
    };
    let base = pdb.boundary().map_or(0, |b| b + 1);
    let Ok(section) = Section::new(&pdb, base, pdb.record_count()) else {
        return;
    };
    let _ = kf8_parts_for_inspection(&section);
});
