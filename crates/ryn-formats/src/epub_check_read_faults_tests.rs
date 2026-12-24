use std::io::Cursor;
use std::sync::Arc;

use super::*;
use crate::test_zip::{CONTAINER, FailingRange, break_checksums, file_of, stored_zip};

const OPF: &str = r#"<package version="3.0"><manifest>
<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
</manifest><spine toc="ncx"/></package>"#;

const ENCRYPTION: &str = r#"<encryption><EncryptedData><EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/></EncryptedData></encryption>"#;

fn book() -> Vec<u8> {
    stored_zip(&[
        ("META-INF/encryption.xml".to_owned(), ENCRYPTION.into()),
        ("OPS/content.opf".to_owned(), OPF.into()),
        ("OPS/toc.ncx".to_owned(), b"<ncx/>".to_vec()),
    ])
}

fn check_with_a_fault_at(bytes: &[u8], at: usize) -> Result<EpubHealth, FormatError> {
    check_source(Box::new(FailingRange {
        bytes: Cursor::new(bytes.to_vec()),
        range: at as u64..at as u64 + 1,
        faults: Arc::new(usize::MAX.into()),
    }))
}

#[test]
fn a_disk_error_in_any_part_that_the_check_reads_is_no_result() {
    let bytes = book();
    let name_after = |signature: &[u8], header: usize, entry: &str| {
        let is_record = |at: &usize| {
            bytes[*at..].starts_with(signature)
                && bytes[at + header..].starts_with(entry.as_bytes())
        };
        (0..bytes.len() - header).find(is_record).unwrap() + header
    };
    let places = |entry: &str| {
        let local = name_after(b"PK\x03\x04", 30, entry);
        let central = name_after(b"PK\x01\x02", 46, entry);
        [local - 30, local + entry.len(), central]
    };
    for entry in [
        "META-INF/encryption.xml",
        "META-INF/container.xml",
        "OPS/content.opf",
        "OPS/toc.ncx",
    ] {
        for at in places(entry) {
            let result = check_with_a_fault_at(&bytes, at);
            assert!(
                matches!(result, Err(FormatError::Io(_))),
                "{entry}, byte {at}: {result:?}"
            );
        }
    }
}

#[test]
fn a_damaged_container_or_package_is_not_reported_as_missing() {
    for damaged in [CONTAINER, OPF.as_bytes()] {
        let mut bytes = book();
        break_checksums(&mut bytes, damaged);
        let result = check(file_of(&bytes).path());
        assert!(
            matches!(result, Err(FormatError::Malformed(_))),
            "{result:?}"
        );
    }
}
