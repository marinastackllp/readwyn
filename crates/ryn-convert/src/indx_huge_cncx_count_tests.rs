use std::time::Duration;

use super::tests::{cncx_record, index_records};
use super::*;
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

#[test]
fn fuzz_a_huge_cncx_count_does_not_stall_the_index_reader() {
    let (cncx, offsets) = cncx_record(&["Zoo"]);
    let mut index = index_records(&[(1, 1, 0x01)], &[("000", vec![(1, offsets)])], &[&cncx]);
    index[0][52..56].copy_from_slice(&u32::MAX.to_be_bytes());
    let mut records = vec![record0(1, 0, 0, &[], &[])];
    records.extend(index);
    let data = pdb("I", b"BOOKMOBI", &records);
    let label = ryn_test_rules::cpu::within(
        Duration::from_millis(500),
        "the read of an index with a CNCX count of u32::MAX",
        move || {
            let pdb = Pdb::parse(&data).unwrap();
            let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
            let index = Index::read(&section, 1).unwrap();
            let offset = index.entries[0].tag(1).unwrap();
            index.cncx(offset).map(<[u8]>::to_vec)
        },
    );
    assert_eq!(label.as_deref(), Some(&b"Zoo"[..]));
}
