use super::*;
use ryn_fixtures::{BookSpec, MobiCompression, books, protection};

fn protected(bytes: &[u8], format: Format) -> Result<bool, FormatError> {
    is_protected(crate::test_zip::file_of(bytes).path(), format)
}

fn spec() -> BookSpec {
    BookSpec::new("Emma", "Jane Austen")
}

#[test]
fn an_epub_with_another_encryption_than_of_fonts_is_protected() {
    let plain = books::epub(&spec());
    assert!(!protected(&plain, Format::Epub).unwrap());
    let fonts =
        protection::epub_with_encryption(plain.clone(), "http://www.idpf.org/2008/embedding");
    assert!(!protected(&fonts, Format::Epub).unwrap());
    assert!(protected(&protection::epub(plain), Format::Epub).unwrap());
}

#[test]
fn a_kepub_with_the_rights_of_the_store_is_protected() {
    let plain = books::kepub(&spec(), "OEBPS");
    assert!(!protected(&plain, Format::Epub).unwrap());
    assert!(protected(&protection::kepub(plain), Format::Epub).unwrap());
}

#[test]
fn a_mobi_with_an_encryption_in_record_0_is_protected() {
    let plain = books::mobi(&spec(), MobiCompression::PalmDoc);
    assert!(!protected(&plain, Format::Mobi).unwrap());
    assert!(protected(&protection::mobi(plain), Format::Mobi).unwrap());
}

#[test]
fn a_pdf_with_an_encrypt_entry_is_protected() {
    let plain = books::pdf(&spec());
    assert!(!protected(&plain, Format::Pdf).unwrap());
    let text = String::from_utf8_lossy(&plain).into_owned();
    let encrypted = text.replacen("/Root", "/Encrypt 1 0 R /Root", 1);
    assert_ne!(text, encrypted);
    assert!(protected(encrypted.as_bytes(), Format::Pdf).unwrap());
}

#[test]
fn a_file_cut_short_is_an_error_and_not_an_open_book() {
    for (bytes, format) in [
        (books::epub(&spec()), Format::Epub),
        (books::mobi(&spec(), MobiCompression::None), Format::Mobi),
    ] {
        assert!(protected(&bytes[..90], format).is_err());
    }
}
