use std::time::Duration;

use crate::common::write_temp;
use ryn_api::Format;
use ryn_formats::read_metadata;

fn mobi_with_exth(kind: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..4].copy_from_slice(b"test");
    out[60..68].copy_from_slice(b"BOOKMOBI");
    out[76..78].copy_from_slice(&1u16.to_be_bytes());
    let record0_start: u32 = 78 + 8 + 2;
    out.extend_from_slice(&record0_start.to_be_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&[0; 2]);

    let header_length: u32 = 0xE8;
    let mut record0 = vec![0u8; 16 + header_length as usize];
    record0[0..2].copy_from_slice(&1u16.to_be_bytes());
    record0[16..20].copy_from_slice(b"MOBI");
    record0[20..24].copy_from_slice(&header_length.to_be_bytes());
    record0[0x1C..0x20].copy_from_slice(&65001u32.to_be_bytes());
    record0[0x6C..0x70].copy_from_slice(&u32::MAX.to_be_bytes());
    record0[0x80..0x84].copy_from_slice(&0x40u32.to_be_bytes());

    let record_len = 8 + payload.len() as u32;
    record0.extend_from_slice(b"EXTH");
    record0.extend_from_slice(&(12 + record_len).to_be_bytes());
    record0.extend_from_slice(&1u32.to_be_bytes());
    record0.extend_from_slice(&kind.to_be_bytes());
    record0.extend_from_slice(&record_len.to_be_bytes());
    record0.extend_from_slice(payload);

    out.extend_from_slice(&record0);
    out
}

/// 17,000 different names: `aaa`, `baa`, `caa`.
fn many_names() -> Vec<u8> {
    let letter = |n: usize| b'a' + (n % 26) as u8;
    let names: Vec<[u8; 3]> = (0..17_000)
        .map(|n| [letter(n), letter(n / 26), letter(n / 676)])
        .collect();
    names.join(&b';')
}

#[test]
fn fuzz_mobi_many_subjects_or_authors_give_a_bounded_list_in_bounded_time() {
    for (what, kind) in [("subjects", 105), ("authors", 100)] {
        let (_dir, path) = write_temp("book.mobi", &mobi_with_exth(kind, &many_names()));
        let meta = ryn_test_rules::cpu::within(Duration::from_secs(1), what, move || {
            read_metadata(&path, Format::Mobi).unwrap()
        });
        let list = match kind {
            105 => meta.subjects,
            _ => meta.authors,
        };
        assert_eq!(list.len(), 1_000, "{what}");
        assert_eq!(list[..2], ["aaa", "baa"], "{what}");
    }
}

#[test]
fn a_repeated_subject_counts_once_and_the_name_of_the_database_is_the_title() {
    let book = mobi_with_exth(105, b"Fiction; History; Fiction");
    let (_dir, path) = write_temp("book.mobi", &book);
    let meta = read_metadata(&path, Format::Mobi).unwrap();
    assert_eq!(meta.subjects, ["Fiction", "History"]);
    assert_eq!(meta.title.as_deref(), Some("test"));
}
