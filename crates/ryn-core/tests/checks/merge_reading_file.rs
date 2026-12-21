//! "Merge" of two duplicates gives the kept book the reading place of the copy that the
//! user read, and the kept book then reads the file that the place belongs to
//! (`docs/library/health.md`, "Merge"; `docs/storage.md`, "File groups"). A kept book with
//! an older MOBI would else read the converted MOBI, where the place of the EPUB is not.

#[path = "../support/mod.rs"]
mod support;

use std::io::{Cursor, Write};

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice, BookMerge};
use ryn_api::{BookId, ReadingPosition};
use ryn_fixtures::books::{self, BookSpec, MobiCompression};
use support::Env;
use zip::write::SimpleFileOptions;

const ISBN: &str = "9780441013593";

fn paragraphs() -> Vec<String> {
    (1..=40)
        .map(|n| {
            format!(
                "Paragraph {n} of the desert: the spice flowed under the sand of Arrakis, \
                 and the worm number {n} turned toward the sietch at dusk."
            )
        })
        .collect()
}

/// An EPUB 3 (the publisher's file of the book): one chapter with the paragraphs, a
/// navigation document, and the ISBN.
fn epub3(paragraphs: &[String]) -> Vec<u8> {
    let body: String = paragraphs.iter().map(|p| format!("<p>{p}</p>\n")).collect();
    let chapter = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"en\" lang=\"en\">\n\
         <head><title>Dune</title></head>\n<body>\n<h1>Book One</h1>\n{body}</body>\n</html>\n"
    );
    let nav = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"en\" lang=\"en\">\n\
         <head><title>Contents</title></head>\n<body>\n\
         <nav epub:type=\"toc\" id=\"toc\"><h1>Contents</h1>\n<ol><li><a href=\"text/book-one.xhtml\">Book One</a></li></ol>\n</nav>\n\
         </body>\n</html>\n";
    let package = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\" xml:lang=\"en\">\n\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
         <dc:identifier id=\"uid\">urn:isbn:{ISBN}</dc:identifier>\n\
         <dc:title>Dune</dc:title>\n<dc:creator>Frank Herbert</dc:creator>\n<dc:language>en</dc:language>\n\
         <meta property=\"dcterms:modified\">2026-11-20T00:00:00Z</meta>\n\
         </metadata>\n<manifest>\n\
         <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n\
         <item id=\"c1\" href=\"text/book-one.xhtml\" media-type=\"application/xhtml+xml\"/>\n\
         </manifest>\n<spine>\n<itemref idref=\"c1\"/>\n</spine>\n</package>\n"
    );
    let files: Vec<(&str, Vec<u8>)> = vec![
        ("mimetype", b"application/epub+zip".to_vec()),
        (
            "META-INF/container.xml",
            b"<?xml version=\"1.0\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n<rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles>\n</container>\n".to_vec(),
        ),
        ("OEBPS/content.opf", package.into_bytes()),
        ("OEBPS/nav.xhtml", nav.as_bytes().to_vec()),
        ("OEBPS/text/book-one.xhtml", chapter.into_bytes()),
    ];
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = SimpleFileOptions::default();
    for (path, bytes) in files {
        let options = if path == "mimetype" { stored } else { deflated };
        zip.start_file(path, options).unwrap();
        zip.write_all(&bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_merge_into_a_book_with_an_older_mobi_keeps_the_place_of_the_epub_that_was_read() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let text = paragraphs();

    // 1. Long ago the user added the MOBI of the book. It converts to an EPUB 3. The user
    // never read it.
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.isbn = Some(ISBN.to_owned());
    spec.chapters = vec![text.clone()];
    let report = env
        .core
        .add_books(
            &lib,
            &[env.file("dune.mobi", &books::mobi(&spec, MobiCompression::PalmDoc))],
        )
        .unwrap();
    let kept: BookId = report.added[0];
    let _ = env.core.convert_library(&lib).unwrap();
    assert!(
        env.core
            .book(&lib, kept)
            .unwrap()
            .files
            .iter()
            .any(|f| f.converted_from.is_some()),
        "setup: the MOBI has its converted EPUB 3"
    );

    // 2. Later the user added the publisher's EPUB 3 as a book of its own.
    let report = env
        .core
        .add_books(&lib, &[env.file("dune.epub", &epub3(&text))])
        .unwrap();
    let other: BookId = match report.review.first() {
        Some(review) => {
            let added = env
                .core
                .add_reviewed(
                    &lib,
                    &[AddChoice {
                        path: review.path.clone(),
                        action: AddAction::NewBook,
                    }],
                )
                .unwrap();
            added.added[0]
        }
        None => report.added[0],
    };
    assert_ne!(other, kept, "setup: two books");
    let _ = env.core.convert_library(&lib).unwrap();

    // 3. The user reads the EPUB 3 far into its chapter.
    let reader = env.core.open_reader(&lib, other).unwrap();
    let place = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 3_000,
    };
    env.core.set_reading_position(&lib, other, &place).unwrap();
    env.core.close_reader(&lib, other).unwrap();

    // 4. Library health shows the two as duplicates. "Merge", keeping the first book.
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![other],
                files: vec![],
            },
        )
        .unwrap();
    let detail = env.core.book(&lib, kept).unwrap();
    assert!(
        detail.publisher_epub().is_some(),
        "setup: the kept book has the EPUB 3 that the user read: {:?}",
        detail.files
    );

    // 5. The user opens the kept book.
    let opened = env.core.open_reader(&lib, kept).unwrap();
    env.core.close_reader(&lib, kept).unwrap();
    assert_eq!(
        opened.position,
        Some(place),
        "after the merge, the kept book reads another file (chapters {:?}) than the EPUB \
         whose place the merge gave it: the place of the copy that the user read is not found, \
         the reader opens at an estimate, and the next page turn writes over the place",
        opened.chapters
    );
}
