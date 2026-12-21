#![no_main]

use libfuzzer_sys::fuzz_target;

// A timeout input of this target did not minimize. Its regression test is
// crates/ryn-convert/tests/checks/pdb_dump_huge_cncx_count.rs.

fuzz_target!(|data: &[u8]| {
    let _ = ryn_convert::dump(data);
});
