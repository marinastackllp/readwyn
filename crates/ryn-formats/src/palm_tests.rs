use super::*;

#[test]
fn the_fields_of_a_file_head_are_read_in_place() {
    let mut head = vec![0u8; 94];
    head[..4].copy_from_slice(b"Name");
    head[60..68].copy_from_slice(b"BOOKMOBI");
    head[76..78].copy_from_slice(&2u16.to_be_bytes());
    head[78..82].copy_from_slice(&96u32.to_be_bytes());
    head[82..86].copy_from_slice(&7u32.to_be_bytes());
    head[86..90].copy_from_slice(&200u32.to_be_bytes());
    assert!(is_book(&head));
    assert_eq!(database_name(&head), b"Name");
    assert_eq!(record_count(&head), Some(2));
    assert_eq!(record_start(&head, 0), Some(96));
    assert_eq!(record_id(&head, 0), Some(7));
    assert_eq!(record_start(&head, 1), Some(200));
    assert_eq!(record_start(&head, 2), None);
}

#[test]
fn a_name_has_at_most_32_bytes() {
    assert_eq!(database_name(&[b'a'; 40]), [b'a'; 32]);
    assert_eq!(database_name(b"ab"), b"ab");
    assert_eq!(database_name(b""), b"");
    assert_eq!(database_name(b"\0ab"), b"");
}

#[test]
fn a_book_has_one_of_two_types() {
    let mut head = vec![0u8; 68];
    assert!(!is_book(&head));
    head[60..68].copy_from_slice(b"TEXtREAd");
    assert!(is_book(&head));
    assert!(!is_book(&head[..67]));
}

#[test]
fn the_metadata_reader_takes_an_exth_block_that_the_converter_leaves_out() {
    let mut r = vec![0u8; MOBI_HEADER + 232];
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&232u32.to_be_bytes());
    r[0x80..0x84].copy_from_slice(&u32::MAX.to_be_bytes());
    r.extend(b"EXTH");
    r.extend(21u32.to_be_bytes());
    r.extend(1u32.to_be_bytes());
    r.extend(100u32.to_be_bytes());
    r.extend(9u32.to_be_bytes());
    r.push(b'A');
    assert!(Header::parse(&r).unwrap().exth.is_empty());
    let exth = Header::parse_for_metadata(&r).unwrap().exth;
    assert_eq!(exth, [(100, b"A".to_vec())]);
    r[0x80..0x84].copy_from_slice(&0x20u32.to_be_bytes());
    assert!(Header::parse(&r).unwrap().exth.is_empty());
    assert!(Header::parse_for_metadata(&r).unwrap().exth.is_empty());
    r[0x80..0x84].copy_from_slice(&0x40u32.to_be_bytes());
    assert_eq!(Header::parse(&r).unwrap().exth.len(), 1);
}

#[test]
fn a_short_exth_entry_ends_the_list_with_or_without_empty_data() {
    let mut r = vec![0u8; MOBI_HEADER + 8];
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&8u32.to_be_bytes());
    r.extend(b"EXTH");
    r.extend(0u32.to_be_bytes());
    r.extend(3u32.to_be_bytes());
    for (kind, size) in [(1u32, 8u32), (2, 7), (3, 8)] {
        r.extend(kind.to_be_bytes());
        r.extend(size.to_be_bytes());
    }
    let record = Record0::new(&r);
    let stops: Vec<_> = record.exth(ShortEntry::Stops).collect();
    assert_eq!(stops, [(1, &[][..])]);
    let empty: Vec<_> = record.exth(ShortEntry::GivesNoData).collect();
    assert_eq!(empty, [(1, &[][..]), (2, &[][..])]);
}

#[test]
fn sec_many_flows_of_one_byte_become_a_bounded_count_of_flows() {
    const FLOWS: usize = MAX_FLOWS + 100;
    let mut fdst = b"FDST".to_vec();
    for n in [12, FLOWS]
        .into_iter()
        .chain((0..FLOWS).flat_map(|at| [at, at + 1]))
    {
        fdst.extend_from_slice(&(n as u32).to_be_bytes());
    }
    let mut head = vec![0u8; MOBI_HEADER + 232];
    head[16..20].copy_from_slice(b"MOBI");
    head[20..24].copy_from_slice(&232u32.to_be_bytes());
    let header = Header::parse(&head).expect("a header");
    let flows = header.flows(FLOWS, |_| Some(&fdst));
    assert_eq!(flows.len(), MAX_FLOWS);
}
