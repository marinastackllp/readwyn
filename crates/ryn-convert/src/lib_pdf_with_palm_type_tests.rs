//! A valid PDF whose first comment puts `BOOKMOBI` at offset 60. `classify` took it for a
//! Palm database, and the MOBI reader failed on the PDF bytes.

use super::*;
use ryn_fixtures::books::{BookSpec, pdf};

#[test]
fn sec_a_pdf_with_a_palm_type_in_its_first_comment_classifies_as_a_pdf() {
    let body = pdf(&BookSpec::new("Zoo Book", "Zoo Author"));
    let mut bytes = format!("%PDF-1.7\n%{}BOOKMOBI\n", "Z".repeat(50)).into_bytes();
    bytes.extend_from_slice(&body[9..]);
    assert_eq!(&bytes[60..68], b"BOOKMOBI");
    assert_eq!(classify(&bytes).unwrap(), SourceKind::Pdf);
}
