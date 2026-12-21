//! A written Palm database holds its record count in a `u16` and each record offset in a
//! `u32`. A list that does not fit is refused, not written with a wrapped value.

use super::*;
use crate::mobi::tests::record0;
use crate::pdb::tests::pdb;

fn original(data: &[u8]) -> Pdb<'_> {
    Pdb::parse(data).unwrap()
}

#[test]
fn a_combo_file_whose_kf8_file_needs_too_many_records_is_refused() {
    // The MOBI 6 header names record 3 as the first image. Each small record after it is
    // a record of the KF8 book and also one of its resources, so the KF8 file would have
    // about twice the records of the combo file.
    let mut records = vec![
        record0(1, 0, 0, &[(0x6C, 3)], &[]),
        b"BOUNDARY".to_vec(),
        record0(1, 0, 0, &[], &[]),
    ];
    records.resize(usize::from(u16::MAX), vec![b'x']);
    let data = pdb("Combo", b"BOOKMOBI", &records);
    assert!(matches!(
        split_combo(&data),
        Err(ConvertError::Unsupported(_))
    ));
}

#[test]
fn the_largest_count_of_records_is_written() {
    let data = pdb("X", b"BOOKMOBI", &[b"zero".to_vec()]);
    let empty: &[u8] = &[];
    let records = vec![empty; usize::from(u16::MAX)];
    let out = write_pdb(&original(&data), &records).unwrap();
    assert_eq!(out[76..78], [0xFF, 0xFF]);
}

#[test]
fn one_record_more_than_the_list_can_count_is_refused() {
    let data = pdb("X", b"BOOKMOBI", &[b"zero".to_vec()]);
    let empty: &[u8] = &[];
    let records = vec![empty; usize::from(u16::MAX) + 1];
    assert!(matches!(
        write_pdb(&original(&data), &records),
        Err(ConvertError::Unsupported(_))
    ));
}

#[test]
fn a_file_past_the_range_of_the_offsets_is_refused() {
    // Zeroed memory that nothing touches: the check comes before any copy.
    let big = vec![0u8; 1 << 30];
    let data = pdb("X", b"BOOKMOBI", &[b"zero".to_vec()]);
    let records = vec![big.as_slice(); 5];
    assert!(matches!(
        write_pdb(&original(&data), &records),
        Err(ConvertError::Unsupported(_))
    ));
}
