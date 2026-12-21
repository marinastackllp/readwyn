use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_formats::pdf::read_metadata_bytes;
use ryn_formats::{EmbeddedMetadata, FormatError, MAX_METADATA_LIST};

fn read_metadata_within_10_s(data: Vec<u8>) -> Result<EmbeddedMetadata, FormatError> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(read_metadata_bytes(&data));
    });
    receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("read_metadata_bytes did not return within 10 s")
}

fn pdf_with_info(entries: &[u8]) -> Vec<u8> {
    let mut pdf = b"%PDF-1.4\n1 0 obj\n<< ".to_vec();
    pdf.extend_from_slice(entries);
    pdf.extend_from_slice(b" >>\nendobj\ntrailer\n<< /Info 1 0 R >>\n%%EOF\n");
    pdf
}

#[test]
fn fuzz_pdf_scan_of_many_unterminated_strings_returns() {
    // Each `obj` starts a literal string that never closes. If the reader parses each
    // string to the end of the file, the scan takes time quadratic in the file size.
    let mut pdf = b"%PDF-1.4\n".to_vec();
    for _ in 0..100_000 {
        pdf.extend_from_slice(b"1 0 obj (");
    }
    let result = read_metadata_within_10_s(pdf);
    assert!(result.is_err());
}

#[test]
fn fuzz_pdf_author_with_many_ands_returns() {
    let mut entries = b"/Author (".to_vec();
    for _ in 0..400_000 {
        entries.extend_from_slice(b"a and ");
    }
    entries.extend_from_slice(b"b)");
    let meta = read_metadata_within_10_s(pdf_with_info(&entries)).unwrap();
    assert_eq!(meta.authors, ["a", "b"]);
}

#[test]
fn fuzz_pdf_author_with_many_distinct_names_returns() {
    let mut entries = b"/Author (".to_vec();
    for i in 0..200_000 {
        entries.extend_from_slice(format!("a{i},").as_bytes());
    }
    entries.push(b')');
    let meta = read_metadata_within_10_s(pdf_with_info(&entries)).unwrap();
    // The list stops at its limit (`docs/security.md`), and the read still returns.
    assert_eq!(meta.authors.len(), MAX_METADATA_LIST);
}

#[test]
fn fuzz_pdf_keywords_with_many_distinct_subjects_returns() {
    let mut entries = b"/Keywords (".to_vec();
    for i in 0..200_000 {
        entries.extend_from_slice(format!("k{i},").as_bytes());
    }
    entries.push(b')');
    let meta = read_metadata_within_10_s(pdf_with_info(&entries)).unwrap();
    // The list stops at its limit (`docs/security.md`), and the read still returns.
    assert_eq!(meta.subjects.len(), MAX_METADATA_LIST);
}
