use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::tests::index_records;
use super::*;
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

#[test]
fn fuzz_a_huge_cncx_count_does_not_stall_the_index_reader() {
    let mut index = index_records(&[(1, 1, 0x01)], &[("000", vec![(1, vec![7])])], &[]);
    index[0][52..56].copy_from_slice(&u32::MAX.to_be_bytes());
    let mut records = vec![record0(1, 0, 0, &[], &[])];
    records.extend(index);
    let data = pdb("I", b"BOOKMOBI", &records);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let pdb = Pdb::parse(&data).unwrap();
        let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
        let mut entries = Vec::new();
        for _ in 0..4 {
            entries.push(
                Index::read(&section, 1)
                    .map(|i| i.entries.len())
                    .map_err(|e| e.to_string()),
            );
        }
        let _ = tx.send(entries);
    });
    let got = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        got.is_ok(),
        "four reads of an index with a CNCX count of u32::MAX took more than 10 s"
    );
}
