mod common;

use common::builders::{build_pdf, handmade_pdf};
use common::{full_spec, long_spec, write_temp};
use ryn_api::Format;
use ryn_fixtures::books::{BookSpec, pdf};
use ryn_formats::{FormatError, extract_text, read_metadata, word_count};

#[test]
fn reads_pdf_info_metadata() {
    let spec = full_spec();
    let (_dir, path) = write_temp("book.pdf", &pdf(&spec));
    let meta = read_metadata(&path, Format::Pdf).unwrap();
    assert_eq!(meta.title.as_deref(), Some("The Left Hand of Darkness"));
    assert_eq!(meta.authors, vec!["Ursula K. Le Guin", "Second Author"]);
    assert_eq!(meta.subjects, vec!["Science Fiction", "Classics"]);
    // The CreationDate of the Info dictionary is the date of the file, not of the
    // publication: the book gets no publication date from it.
    assert_eq!(meta.pubdate, None);
    // The fixture PDF has no language, ISBN, description, publisher, series, or cover.
    assert!(meta.languages.is_empty());
    assert!(meta.identifiers.is_empty());
    assert_eq!(meta.description, None);
    assert_eq!(meta.publisher, None);
    assert_eq!(meta.series, None);
    assert_eq!(meta.cover, None);
}

#[test]
fn a_pdf_author_in_the_form_last_first_is_one_author() {
    // Library catalogues, scanning services, and LaTeX write the author "Last, First".
    let spec = BookSpec::new("Pride and Prejudice", "Austen, Jane");
    let (_dir, path) = write_temp("pride-and-prejudice.pdf", &pdf(&spec));
    let meta = read_metadata(&path, Format::Pdf).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Pride and Prejudice"));
    assert_eq!(meta.authors, ["Jane Austen"]);
}

#[test]
fn a_pdf_of_a_company_or_an_author_with_a_degree_has_one_author() {
    for author in ["Merriam-Webster, Inc.", "Jane Doe, MBA"] {
        let spec = BookSpec::new("A Dictionary", author);
        let (_dir, path) = write_temp("dictionary.pdf", &pdf(&spec));
        assert_eq!(read_metadata(&path, Format::Pdf).unwrap().authors, [author]);
    }
}

#[test]
fn reads_utf16_pdf_metadata() {
    let mut spec = BookSpec::new("அறம்", "ஜெயமோகன்");
    spec.chapters = vec![vec!["ASCII text only.".to_owned()]];
    let (_dir, path) = write_temp("book.pdf", &pdf(&spec));
    let meta = read_metadata(&path, Format::Pdf).unwrap();
    assert_eq!(meta.title.as_deref(), Some("அறம்"));
    assert_eq!(meta.authors, vec!["ஜெயமோகன்"]);
    assert_eq!(
        extract_text(&path, Format::Pdf).unwrap(),
        "ASCII text only."
    );
}

#[test]
fn extracts_pdf_text_in_page_order() {
    let (_dir, path) = write_temp("book.pdf", &pdf(&full_spec()));
    assert_eq!(
        extract_text(&path, Format::Pdf).unwrap(),
        "Winter is a world.\nGenly Ai arrives.\nThe king is pregnant."
    );
}

#[test]
fn pdf_word_count_matches_the_spec() {
    let spec = long_spec();
    let (_dir, path) = write_temp("book.pdf", &pdf(&spec));
    assert_eq!(word_count(&path, Format::Pdf).unwrap(), spec.word_count());
}

#[test]
fn reads_handmade_pdf_metadata() {
    let (_dir, path) = write_temp("book.pdf", &handmade_pdf());
    let meta = read_metadata(&path, Format::Pdf).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Café (draft)"));
    assert_eq!(meta.authors, vec!["Ann Smith", "Bob Jones", "Cy"]);
    assert_eq!(meta.description.as_deref(), Some("A short description."));
    assert_eq!(meta.subjects, vec!["alpha", "beta", "gamma"]);
    // The CreationDate (D:2001) is the date of the file.
    assert_eq!(meta.pubdate, None);
    assert_eq!(meta.languages, vec!["ta"]);
}

#[test]
fn extracts_handmade_pdf_text() {
    let (_dir, path) = write_temp("book.pdf", &handmade_pdf());
    assert_eq!(
        extract_text(&path, Format::Pdf).unwrap(),
        "Hello world\nSecond\nline\nஅஆஇ அ"
    );
}

#[test]
fn an_encrypted_pdf_is_unsupported() {
    let objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec(),
        b"<< /Filter /Standard /V 1 /R 2 /O (x) /U (y) /P -4 >>".to_vec(),
    ];
    let bytes = build_pdf(&objects, "<< /Size 4 /Root 1 0 R /Encrypt 3 0 R >>");
    let (_dir, path) = write_temp("book.pdf", &bytes);
    assert!(matches!(
        read_metadata(&path, Format::Pdf),
        Err(FormatError::Unsupported(_))
    ));
    assert!(matches!(
        extract_text(&path, Format::Pdf),
        Err(FormatError::Unsupported(_))
    ));
}

#[test]
fn a_pdf_without_objects_is_malformed() {
    let (_dir, path) = write_temp("book.pdf", b"%PDF-1.4\nnothing here\n%%EOF\n");
    assert!(matches!(
        read_metadata(&path, Format::Pdf),
        Err(FormatError::Malformed(_))
    ));
    assert!(matches!(
        extract_text(&path, Format::Pdf),
        Err(FormatError::Malformed(_))
    ));
}
