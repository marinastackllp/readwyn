use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::Format;
use ryn_formats::{EmbeddedMetadata, FormatError, read_metadata};

/// Builds a MOBI file with one record: record 0 with a PalmDOC header, a UTF-8 MOBI
/// header of 0xE8 bytes, and an EXTH block with one record of `kind` that holds
/// `payload`. The file has no text records.
fn mobi_with_exth(kind: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..4].copy_from_slice(b"test");
    out[60..68].copy_from_slice(b"BOOKMOBI");
    out[76..78].copy_from_slice(&1u16.to_be_bytes());
    // The record list: one entry (offset and attributes), then two bytes of padding.
    let record0_start: u32 = 78 + 8 + 2;
    out.extend_from_slice(&record0_start.to_be_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&[0; 2]);

    let header_length: u32 = 0xE8;
    let mut record0 = vec![0u8; 16 + header_length as usize];
    // PalmDOC header: no compression, no text records, no encryption.
    record0[0..2].copy_from_slice(&1u16.to_be_bytes());
    record0[16..20].copy_from_slice(b"MOBI");
    record0[20..24].copy_from_slice(&header_length.to_be_bytes());
    record0[0x1C..0x20].copy_from_slice(&65001u32.to_be_bytes());
    // The full name: offset 0, length 0.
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

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("ryn-hardening-{}-{name}.mobi", std::process::id()))
}

fn read_metadata_with_timeout(path: PathBuf) -> Option<Result<EmbeddedMetadata, FormatError>> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(read_metadata(&path, Format::Mobi));
    });
    receive.recv_timeout(Duration::from_secs(10)).ok()
}

fn many_distinct_parts() -> Vec<u8> {
    let mut payload = Vec::with_capacity(200_000 * 6);
    for i in 0..200_000u32 {
        if i > 0 {
            payload.push(b';');
        }
        let mut n = i;
        for _ in 0..5 {
            payload.push(b'a' + (n % 26) as u8);
            n /= 26;
        }
    }
    payload
}

/// The subjects of EXTH 105 are split on `;` and deduplicated. A deduplication that
/// compares each part with every earlier part takes quadratic time: 200,000 distinct
/// parts (about 1.2 MB) take about 2 * 10^10 comparisons.
#[test]
fn fuzz_mobi_many_subjects_read_in_bounded_time() {
    let path = temp_path("many-subjects");
    std::fs::write(&path, mobi_with_exth(105, &many_distinct_parts())).unwrap();
    let result = read_metadata_with_timeout(path)
        .expect("read_metadata of 200,000 subjects did not finish in 10 s");
    assert!(result.is_ok(), "read_metadata failed: {result:?}");
}

/// The authors of EXTH 100 are split on `&` and `;` and deduplicated in the same way
/// as the subjects.
#[test]
fn fuzz_mobi_many_authors_read_in_bounded_time() {
    let path = temp_path("many-authors");
    std::fs::write(&path, mobi_with_exth(100, &many_distinct_parts())).unwrap();
    let result = read_metadata_with_timeout(path)
        .expect("read_metadata of 200,000 authors did not finish in 10 s");
    assert!(result.is_ok(), "read_metadata failed: {result:?}");
}

/// A small well-formed file with an EXTH subject reads, so the builder above is valid.
#[test]
fn fuzz_mobi_exth_builder_gives_a_readable_file() {
    let path = temp_path("builder");
    std::fs::write(&path, mobi_with_exth(105, b"Fiction; History; Fiction")).unwrap();
    let meta = read_metadata_with_timeout(path)
        .expect("read_metadata did not finish in 10 s")
        .expect("a readable MOBI file");
    assert_eq!(meta.subjects, vec!["Fiction", "History"]);
    assert_eq!(meta.title.as_deref(), Some("test"));
}
