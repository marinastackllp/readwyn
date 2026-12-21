//! The format of a Palm database with hostile files: a MOBI book whose first bytes are the
//! `mimetype` entry of an EPUB, and a Plucker database named `.pdb`.

mod common;

use common::builders::zip_file;
use common::write_temp;
use ryn_api::Format;
use ryn_fixtures::books::{BookSpec, MobiCompression, mobi};
use ryn_formats::{detect_format, extract_text, read_metadata};

/// A ZIP local header of a stored entry `mimetype` with `application/epub+zip`: 58 bytes.
fn mimetype_entry() -> Vec<u8> {
    let data = b"application/epub+zip";
    let mut out = b"PK\x03\x04".to_vec();
    out.extend([0x0A, 0x00, 0x00, 0x00, 0x00, 0x00]);
    out.extend([0; 4]);
    out.extend([0; 4]);
    out.extend((data.len() as u32).to_le_bytes());
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(8u16.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend(b"mimetype");
    out.extend(data);
    out
}

#[test]
fn sec_a_mobi_book_that_starts_like_an_epub_is_a_mobi_book() {
    let spec = BookSpec::new("Zoo Book", "Zoo Author");
    let mut bytes = mobi(&spec, MobiCompression::None);
    let entry = mimetype_entry();
    assert_eq!(entry.len(), 58);
    bytes[..58].copy_from_slice(&entry);
    let (_dir, path) = write_temp("Zoo Book.epub", &bytes);
    assert_eq!(detect_format(&path), Some(Format::Mobi));
    let meta = read_metadata(&path, Format::Mobi).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Zoo Book"));
    assert!(extract_text(&path, Format::Mobi).is_ok());
}

#[test]
fn a_zip_file_whose_first_name_puts_bookmobi_at_offset_60_is_no_mobi_book() {
    let name = format!("{}BOOKMOBI-notes.txt", "a".repeat(30));
    let bytes = zip_file(&[(name.as_str(), b"Notes.\n"), ("chap01.htm", b"<p>One.</p>")]);
    assert_eq!(&bytes[60..68], b"BOOKMOBI");
    let (_dir, path) = write_temp("Palm Shadow.oeb", &bytes);
    assert_ne!(detect_format(&path), Some(Format::Mobi));
}

#[test]
fn sec_a_palm_database_of_another_type_is_no_book_file() {
    // A Plucker document: type "Data", creator "Plkr", with two records of text.
    let mut bytes = vec![0u8; 78];
    bytes[..8].copy_from_slice(b"Zoo Book");
    bytes[60..68].copy_from_slice(b"DataPlkr");
    bytes[76..78].copy_from_slice(&2u16.to_be_bytes());
    let first = 78 + 2 * 8;
    bytes.extend((first as u32).to_be_bytes());
    bytes.extend([0; 4]);
    bytes.extend(((first + 5) as u32).to_be_bytes());
    bytes.extend([0; 4]);
    bytes.extend(b"Zoo. Text.");
    for name in ["Zoo Book.pdb", "Zoo Book.prc", "Zoo Book.mobi"] {
        let (_dir, path) = write_temp(name, &bytes);
        assert_eq!(detect_format(&path), None, "{name}");
    }
    // A file too short for a Palm database header still goes by its extension.
    let (_dir, path) = write_temp("Short.pdb", b"short");
    assert_eq!(detect_format(&path), Some(Format::Mobi));
}
