// Tests of `crates/ryn-formats/src/booktext.rs` (`docs/security.md`): an open that keeps
// the text as the file has it reads at most `MAX_FILE_TEXT_BYTES` of documents, so its
// memory stays bounded.

use std::io::Write;

use super::*;

fn epub_of(document: &[u8]) -> tempfile::NamedTempFile {
    let opf = "<package><manifest>\
               <item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
               </manifest><spine><itemref idref=\"a\"/></spine></package>";
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut zip = zip::ZipWriter::new(file.reopen().unwrap());
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("META-INF/container.xml", options).unwrap();
    zip.write_all(
        b"<container><rootfiles><rootfile full-path=\"OPS/content.opf\" \
          media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    )
    .unwrap();
    zip.start_file("OPS/content.opf", options).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();
    zip.start_file("OPS/a.xhtml", options).unwrap();
    zip.write_all(document).unwrap();
    zip.finish().unwrap();
    file
}

/// A chapter of more than `MAX_FILE_TEXT_BYTES` letters without a space, as in the KEPUB of
/// an e-reader: about 16 bytes of memory for each letter with the text as the file has it.
#[test]
fn fix_a_book_over_the_file_text_budget_does_not_open_with_its_file_text() {
    let mut document = Vec::with_capacity(MAX_FILE_TEXT_BYTES + 64);
    document.extend_from_slice(b"<html><body><p>");
    document.resize(MAX_FILE_TEXT_BYTES + 16, b'a');
    document.extend_from_slice(b"</p></body></html>");
    let file = epub_of(&document);
    assert!(matches!(
        BookText::open(file.path()),
        Err(FormatError::Unsupported(_))
    ));
}

#[test]
fn fix_a_book_under_the_file_text_budget_opens_with_its_file_text() {
    let document = b"<html><body><p>The harbor lights came on.</p></body></html>";
    let file = epub_of(document);
    let book = BookText::open(file.path()).unwrap();
    assert_eq!(book.spine().len(), 1);
}
