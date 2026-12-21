#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{MobiPdb, MobiRecord0Header};

// If the input is a Palm database, its record 0 is the input, so the seeds can be whole
// books; else the input is record 0 itself.
fuzz_target!(|data: &[u8]| {
    let pdb = MobiPdb::parse(data).ok();
    let record0 = pdb.as_ref().and_then(|p| p.record(0)).unwrap_or(data);
    if let Ok(header) = MobiRecord0Header::parse(record0) {
        let _ = header.is_utf8();
        let _ = header.version();
        let _ = header.exth_values(100).count();
        let _ = header.exth_u32(201);
    }
});
