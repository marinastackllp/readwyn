use super::*;

#[test]
fn a_file_that_is_not_a_mobi_book_is_refused() {
    assert!(mobi_text(b"PK\x03\x04 not a mobi").is_err());
    assert!(mobi_facts(&[0u8; 10]).is_err());
}
