#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{Pdb, Section, kf8_resource_files};

fuzz_target!(|data: &[u8]| {
    let Ok(pdb) = Pdb::parse(data) else {
        return;
    };
    let base = pdb.boundary().map_or(0, |b| b + 1);
    let Ok(section) = Section::new(&pdb, base, pdb.record_count()) else {
        return;
    };
    let _ = kf8_resource_files(&section);
});
