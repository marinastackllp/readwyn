use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

const NO_INDEX: u32 = u32::MAX;

fn mobi_database(records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..4].copy_from_slice(b"Fuzz");
    out[60..68].copy_from_slice(b"BOOKMOBI");
    out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut offset = 78 + records.len() * 8 + 2;
    for (index, record) in records.iter().enumerate() {
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&((index as u32) * 2).to_be_bytes());
        offset += record.len();
    }
    out.extend_from_slice(&[0, 0]);
    for record in records {
        out.extend_from_slice(record);
    }
    out
}

/// Record 0 of a MOBI 6 book: no compression, UTF-8, one text record of `text_length`
/// bytes, no EXTH, no images, and the NCX index at record `ncx`. The MOBI header is 232
/// bytes long, as in the MOBI 6 books of `corpus/mobi6/`.
fn mobi6_record0(text_length: u32, ncx: u32) -> Vec<u8> {
    let length = 232usize;
    let mut r = vec![0u8; 16 + length];
    r[0..2].copy_from_slice(&1u16.to_be_bytes());
    r[4..8].copy_from_slice(&text_length.to_be_bytes());
    r[8..10].copy_from_slice(&1u16.to_be_bytes());
    r[10..12].copy_from_slice(&4096u16.to_be_bytes());
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&(length as u32).to_be_bytes());
    r[0x18..0x1C].copy_from_slice(&2u32.to_be_bytes());
    r[0x1C..0x20].copy_from_slice(&65001u32.to_be_bytes());
    r[0x24..0x28].copy_from_slice(&6u32.to_be_bytes());
    for at in [0x50usize, 0x54, 0x58, 0x6C, 0x70, 0xA8, 0xC0, 0xC4] {
        r[at..at + 4].copy_from_slice(&NO_INDEX.to_be_bytes());
    }
    r[0xF4..0xF8].copy_from_slice(&ncx.to_be_bytes());
    r
}

/// The records of an NCX index with `per_record * data_records` entries. Each entry has
/// an empty name and one control byte that sets two tags: the byte offset (tag 1) is 0
/// and the parent (tag 21) is entry 0. An entry takes 4 bytes and 2 bytes of the IDXT
/// table.
fn ncx_index_one_parent(per_record: usize, data_records: usize) -> Vec<Vec<u8>> {
    let mut tagx = b"TAGX".to_vec();
    tagx.extend_from_slice(&(12u32 + 3 * 4).to_be_bytes());
    tagx.extend_from_slice(&1u32.to_be_bytes());
    tagx.extend_from_slice(&[1, 1, 0x01, 0]);
    tagx.extend_from_slice(&[21, 1, 0x02, 0]);
    tagx.extend_from_slice(&[0, 0, 0, 1]);
    let mut header = vec![0u8; 192];
    header[..4].copy_from_slice(b"INDX");
    header[4..8].copy_from_slice(&192u32.to_be_bytes());
    header[24..28].copy_from_slice(&(data_records as u32).to_be_bytes());
    header[36..40].copy_from_slice(&((per_record * data_records) as u32).to_be_bytes());
    header.extend_from_slice(&tagx);

    let mut out = vec![header];
    for _ in 0..data_records {
        let mut record = vec![0u8; 192];
        record[..4].copy_from_slice(b"INDX");
        record[4..8].copy_from_slice(&192u32.to_be_bytes());
        let idxt = 192 + per_record * 4;
        record[20..24].copy_from_slice(&(idxt as u32).to_be_bytes());
        record[24..28].copy_from_slice(&(per_record as u32).to_be_bytes());
        for _ in 0..per_record {
            // Name length 0, control byte 0x03, tag 1 = 0, tag 21 = 0.
            record.extend_from_slice(&[0x00, 0x03, 0x80, 0x80]);
        }
        record.extend_from_slice(b"IDXT");
        for k in 0..per_record {
            record.extend_from_slice(&((192 + k * 4) as u16).to_be_bytes());
        }
        out.push(record);
    }
    out
}

/// A MOBI 6 book of about 1.8 MB whose NCX index has 300,000 entries, each a child of
/// entry 0. If the converter puts each child at the front of the list of entry 0, the time
/// grows with the square of the count. The conversion must end (with a book or an error)
/// within 10 s.
#[test]
fn fuzz_a_large_flat_ncx_index_does_not_stall_the_mobi6_converter() {
    let text = b"<p>Hello</p><p>World</p>".to_vec();
    let mut records = vec![mobi6_record0(text.len() as u32, 2), text];
    records.extend(ncx_index_one_parent(15_000, 20));
    let file = mobi_database(&records);
    assert!(file.len() < 2 * 1024 * 1024);
    assert!(matches!(
        ryn_convert::classify(&file),
        Ok(ryn_convert::SourceKind::Mobi(6))
    ));

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(
            ryn_convert::convert(&file)
                .map(|_| ())
                .map_err(|e| e.to_string()),
        );
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => assert!(
            !error.contains("the converter failed on this file"),
            "the converter panicked: {error}"
        ),
        Err(RecvTimeoutError::Timeout) => {
            panic!("the conversion of a file of 1.8 MB took more than 10 s")
        }
        Err(RecvTimeoutError::Disconnected) => panic!("the conversion thread panicked"),
    }
}
