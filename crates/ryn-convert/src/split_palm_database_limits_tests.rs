use super::*;
use crate::mobi::tests::record0;
use crate::pdb::tests::pdb;

fn original(data: &[u8]) -> Pdb<'_> {
    Pdb::parse(data).unwrap()
}

#[test]
fn a_combo_file_whose_kf8_file_needs_too_many_records_is_refused() {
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
    let big = vec![0u8; 1 << 30];
    let data = pdb("X", b"BOOKMOBI", &[b"zero".to_vec()]);
    let records = vec![big.as_slice(); 5];
    assert!(matches!(
        write_pdb(&original(&data), &records),
        Err(ConvertError::Unsupported(_))
    ));
}
