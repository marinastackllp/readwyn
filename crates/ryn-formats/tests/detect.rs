mod common;

use common::write_temp;
use ryn_api::Format;
use ryn_fixtures::books::{BookSpec, MobiCompression, epub, mobi, oeb, pdf};
use ryn_formats::detect_format;

#[test]
fn detects_by_magic_bytes_with_matching_extension() {
    let spec = BookSpec::new("T", "A");
    let (_d1, p1) = write_temp("book.epub", &epub(&spec));
    let (_d2, p2) = write_temp("book.mobi", &mobi(&spec, MobiCompression::PalmDoc));
    let (_d3, p3) = write_temp("book.pdf", &pdf(&spec));
    assert_eq!(detect_format(&p1), Some(Format::Epub));
    assert_eq!(detect_format(&p2), Some(Format::Mobi));
    assert_eq!(detect_format(&p3), Some(Format::Pdf));
}

#[test]
fn magic_bytes_win_over_a_wrong_extension() {
    let spec = BookSpec::new("T", "A");
    let (_d1, p1) = write_temp("book.pdf", &epub(&spec));
    let (_d2, p2) = write_temp("book.epub", &mobi(&spec, MobiCompression::None));
    let (_d3, p3) = write_temp("book.mobi", &pdf(&spec));
    let (_d4, p4) = write_temp("no-extension", &pdf(&spec));
    let (_d5, p5) = write_temp("book.txt", &epub(&spec));
    assert_eq!(detect_format(&p1), Some(Format::Epub));
    assert_eq!(detect_format(&p2), Some(Format::Mobi));
    assert_eq!(detect_format(&p3), Some(Format::Pdf));
    assert_eq!(detect_format(&p4), Some(Format::Pdf));
    assert_eq!(detect_format(&p5), Some(Format::Epub));
}

#[test]
fn falls_back_to_the_extension() {
    let (_d1, p1) = write_temp("book.EPUB", b"not really a book");
    let (_d2, p2) = write_temp("book.azw3", b"");
    let (_d3, p3) = write_temp("book.txt", b"plain text");
    assert_eq!(detect_format(&p1), Some(Format::Epub));
    assert_eq!(detect_format(&p2), Some(Format::Mobi));
    assert_eq!(detect_format(&p3), None);
}

/// A file of zeros, of text, or of an image is no book whatever its extension; a book of each
/// format has its signature.
#[test]
fn only_the_signature_of_a_book_format_makes_a_book() {
    let spec = BookSpec::new("T", "A");
    let (_d1, p1) = write_temp("book.epub", &epub(&spec));
    let (_d2, p2) = write_temp("book.mobi", &mobi(&spec, MobiCompression::PalmDoc));
    let (_d3, p3) = write_temp("book.pdf", &pdf(&spec));
    let (_d4, p4) = write_temp("book.pdf", &[0; 4096]);
    let (_d5, p5) = write_temp("book.mobi", b"not really a book");
    let (_d6, p6) = write_temp("book.cbz", b"");
    assert!(ryn_formats::has_book_signature(&p1).unwrap());
    assert!(ryn_formats::has_book_signature(&p2).unwrap());
    assert!(ryn_formats::has_book_signature(&p3).unwrap());
    assert!(!ryn_formats::has_book_signature(&p4).unwrap());
    assert!(!ryn_formats::has_book_signature(&p5).unwrap());
    assert!(!ryn_formats::has_book_signature(&p6).unwrap());
}

/// A file that does not read gives the error of the read, never "no book": the caller
/// tells a fault of the computer from a damaged file (`docs/storage.md`, "Faults of the
/// computer").
#[test]
fn a_file_that_does_not_read_gives_its_error_not_no_book() {
    let (dir, path) = write_temp("book.epub", b"");
    let missing = ryn_formats::has_book_signature(&path.with_file_name("missing.epub"));
    assert_eq!(
        missing.map_err(|e| e.kind()),
        Err(std::io::ErrorKind::NotFound)
    );
    // A folder opens on Unix and its read fails; on Windows its open fails.
    let folder = dir.path().join("folder.epub");
    std::fs::create_dir(&folder).unwrap();
    assert!(ryn_formats::has_book_signature(&folder).is_err());
}

#[test]
fn a_missing_file_uses_the_extension() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        detect_format(&dir.path().join("missing.pdf")),
        Some(Format::Pdf)
    );
    assert_eq!(detect_format(&dir.path().join("missing")), None);
}

#[test]
fn an_oeb_package_is_detected_by_its_package_file_and_reads_its_metadata() {
    let mut spec = BookSpec::new("An Old Book", "An Old Author");
    spec.chapters = vec![
        vec!["The first page.".into()],
        vec!["The second page.".into()],
    ];
    let (_d, path) = write_temp("book.zip", &oeb(&spec));
    assert_eq!(detect_format(&path), Some(Format::Oeb));
    // The extension does not matter.
    let (_d2, path2) = write_temp("book.epub", &oeb(&spec));
    assert_eq!(detect_format(&path2), Some(Format::Oeb));
    let metadata = ryn_formats::read_metadata(&path, Format::Oeb).unwrap();
    assert_eq!(metadata.title.as_deref(), Some("An Old Book"));
    assert_eq!(metadata.authors, ["An Old Author"]);
    assert_eq!(
        ryn_formats::extract_text(&path, Format::Oeb).unwrap(),
        "The first page.\nThe second page."
    );
    // A PalmDOC file is a MOBI container by its extension too.
    assert_eq!(Format::from_extension("pdb"), Some(Format::Mobi));
}

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn the_7z_and_tar_magic_give_a_comic_archive() {
    let Some(comics) = ryn_test_rules::private::file("corpus/comics") else {
        return;
    };
    let comic = |name: &str| std::fs::read(comics.join(name)).unwrap();
    let (_d1, p1) = write_temp("comic.bin", &comic("night-train-to-kyoto-1.cb7"));
    let (_d2, p2) = write_temp("comic", &comic("harbour-sketches.cbt"));
    let (_d3, p3) = write_temp("comic.epub", b"7z\xBC\xAF\x27\x1C garbage after the magic");
    assert_eq!(detect_format(&p1), Some(Format::Cb7));
    assert_eq!(detect_format(&p2), Some(Format::Cbt));
    assert_eq!(detect_format(&p3), Some(Format::Cb7));
    let mut tar_like = vec![0u8; 600];
    tar_like[257..262].copy_from_slice(b"ustar");
    let (_d4, p4) = write_temp("comic.pdf", &tar_like);
    assert_eq!(detect_format(&p4), Some(Format::Cbt));
}

#[test]
fn a_zip_of_page_images_is_a_cbz() {
    let pages = zip_of(&[
        ("p2.jpg", b"x"),
        ("p1.png", b"y"),
        ("ComicInfo.xml", b"<ComicInfo/>"),
    ]);
    for name in ["comic.zip", "comic", "comic.cbz", "comic.epub"] {
        let (_d, path) = write_temp(name, &pages);
        assert_eq!(detect_format(&path), Some(Format::Cbz), "{name}");
    }
    // A ZIP with the extension `.cbz` is a CBZ without a page image too.
    let text = zip_of(&[("readme.txt", b"no pages")]);
    let (_d1, p1) = write_temp("comic.cbz", &text);
    assert_eq!(detect_format(&p1), Some(Format::Cbz));
    // Without a page image, the extension decides: `.zip` stays an OEB package.
    let (_d2, p2) = write_temp("archive.zip", &text);
    assert_eq!(detect_format(&p2), Some(Format::Oeb));
    let (_d3, p3) = write_temp("archive.bin", &text);
    assert_eq!(detect_format(&p3), None);
    // Images in junk folders are no pages.
    let junk = zip_of(&[("__MACOSX/._p1.jpg", b"x"), (".hidden/p1.jpg", b"y")]);
    let (_d4, p4) = write_temp("archive.bin", &junk);
    assert_eq!(detect_format(&p4), None);
}

#[test]
fn the_epub_and_oeb_rules_come_before_the_comic_rules() {
    let mut spec = BookSpec::new("T", "A");
    spec.cover = Some(ryn_fixtures::books::cover_jpeg([1, 2, 3], [4, 5, 6]));
    let (_d1, p1) = write_temp("book.cbz", &epub(&spec));
    assert_eq!(detect_format(&p1), Some(Format::Epub));
    let (_d2, p2) = write_temp("book.cbz", &oeb(&spec));
    assert_eq!(detect_format(&p2), Some(Format::Oeb));
    let container = zip_of(&[
        ("META-INF/container.xml", b"<container/>"),
        ("images/cover.jpg", b"x"),
    ]);
    let (_d3, p3) = write_temp("book.cbz", &container);
    assert_eq!(detect_format(&p3), Some(Format::Epub));
}

/// A valid PDF whose first comment puts `BOOKMOBI` at offset 60, where a Palm database
/// has its type.
fn pdf_with_palm_type(spec: &BookSpec) -> Vec<u8> {
    let body = pdf(spec);
    assert!(body.starts_with(b"%PDF-1.4\n"));
    let mut bytes = format!("%PDF-1.7\n%{}BOOKMOBI\n", "Z".repeat(50)).into_bytes();
    bytes.extend_from_slice(&body[9..]);
    assert_eq!(&bytes[60..68], b"BOOKMOBI");
    bytes
}

#[test]
fn sec_a_pdf_with_a_palm_type_in_its_first_comment_is_a_pdf() {
    let spec = BookSpec::new("Zoo Book", "Zoo Author");
    let (_d, path) = write_temp("Mobi Header.pdf", &pdf_with_palm_type(&spec));
    assert_eq!(detect_format(&path), Some(Format::Pdf));
    let metadata = ryn_formats::read_metadata(&path, Format::Pdf).unwrap();
    assert_eq!(metadata.title.as_deref(), Some("Zoo Book"));
    // A Palm book whose name starts with the PDF header stays a Palm book.
    let mut book = mobi(&spec, MobiCompression::PalmDoc);
    book[..12].copy_from_slice(b"%PDF-1.4 zoo");
    let (_d2, path2) = write_temp("Zoo Book.pdf", &book);
    assert_eq!(detect_format(&path2), Some(Format::Mobi));
}

/// A file named `.pdf` without the PDF header in its first 1,024 bytes is no PDF that the
/// reader reads.
#[test]
fn the_pdf_header_is_in_the_first_kilobyte_or_the_file_has_none() {
    let mut late = vec![b' '; 1024];
    late.extend_from_slice(&pdf(&BookSpec::new("T", "A")));
    assert!(!ryn_formats::pdf::has_header(&late));
    assert!(ryn_formats::pdf::has_header(&late[5..]));
    let (_d, path) = write_temp("Not A Book.pdf", b"\xFF\xD8\xFF\xE0 a JPEG image");
    assert!(!ryn_formats::pdf::file_has_header(&path).unwrap());
    let (_d2, path2) = write_temp("book.pdf", &pdf(&BookSpec::new("T", "A")));
    assert!(ryn_formats::pdf::file_has_header(&path2).unwrap());
}
