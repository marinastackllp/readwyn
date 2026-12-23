#[path = "../support/mod.rs"]
mod support;

use std::io::{Cursor, Write};

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice};
use ryn_api::{Format, HighlightColor, NewHighlight, ReadingPosition};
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
fn adding_a_mobi_to_a_book_that_i_read_in_epub_3_keeps_my_place_and_my_highlights() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let text = paragraphs();

    let report = env
        .core
        .add_books(&lib, &[env.file("dune.epub", &epub3(&text))])
        .unwrap();
    assert!(report.review.is_empty(), "{report:?}");
    let book = report.added[0];
    let _ = env.core.convert_library(&lib).unwrap();

    let reader = env.core.open_reader(&lib, book).unwrap();
    let chapter_path = reader.chapters[0].clone();
    let path = env.core.book_file(&lib, book).unwrap();
    let chapter_text = ryn_formats::BookText::open(&path)
        .unwrap()
        .chapter(&chapter_path)
        .unwrap()
        .text();
    let quote = "the worm number 30 turned toward the sietch at dusk.";
    let at = chapter_text.find(quote).unwrap();
    let start = chapter_text[..at].chars().count() as u32;
    let end = start + quote.chars().count() as u32;
    let made = env
        .core
        .create_highlight(
            &lib,
            book,
            &NewHighlight {
                chapter: 0,
                start,
                end,
                color: HighlightColor::Pink,
                note: Some("The worms come at dusk.".to_owned()),
            },
        )
        .unwrap();
    let place = ReadingPosition {
        chapter: chapter_path.clone(),
        offset: start,
    };
    env.core.set_reading_position(&lib, book, &place).unwrap();
    let placed = env.core.reader_chapter(&lib, book, 0).unwrap().highlights;
    assert!(
        placed.iter().any(|h| h.id == made.id),
        "setup: the highlight shows in the EPUB 3"
    );
    env.core.close_reader(&lib, book).unwrap();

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
    let review = report
        .review
        .first()
        .expect("setup: the MOBI waits for the review of matching books");
    assert_eq!(review.book.id, book);
    assert!(review.can_add_to, "setup: \"Add to that book\" is offered");
    env.core
        .add_reviewed(
            &lib,
            &[AddChoice {
                path: review.path.clone(),
                action: AddAction::AddTo { book },
            }],
        )
        .unwrap();
    let _ = env.core.convert_library(&lib).unwrap();
    let detail = env.core.book(&lib, book).unwrap();
    assert!(
        detail.row.formats.contains(&Format::Mobi),
        "setup: the book has the MOBI"
    );
    assert!(
        detail.files.iter().any(|f| f.converted_from.is_some()),
        "setup: the MOBI has its converted EPUB 3"
    );

    let reader = env.core.open_reader(&lib, book).unwrap();
    let position = reader.position.clone().expect("my place is stored");
    assert!(
        reader.chapters.contains(&position.chapter),
        "after \"Add to that book\" of a MOBI, the reader opens another file of the book \
         (chapters {:?}), which does not have the chapter of my saved place {:?}: the reader \
         opens at the start, and my next page turn writes over my place",
        reader.chapters,
        position
    );
    let shown = (0..reader.chapters.len() as u32).any(|i| {
        env.core
            .reader_chapter(&lib, book, i)
            .unwrap()
            .highlights
            .iter()
            .any(|h| h.id == made.id)
    });
    assert!(
        shown,
        "after \"Add to that book\" of a MOBI, my highlight (with its note) shows on no page \
         of the book"
    );
}

#[test]
fn an_epub_that_joins_a_mobi_does_not_change_the_file_of_the_book() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.isbn = Some(ISBN.to_owned());
    spec.chapters = vec![paragraphs()];
    let mobi = env.file("dune.mobi", &books::mobi(&spec, MobiCompression::PalmDoc));
    let book = env.core.add_books(&lib, &[mobi]).unwrap().added[0];
    let _ = env.core.convert_library(&lib).unwrap();
    let read = env.core.open_reader(&lib, book).unwrap().chapters;
    env.core.close_reader(&lib, book).unwrap();

    let epub = env.file("dune.epub", &epub3(&paragraphs()));
    let report = env.core.add_books(&lib, &[epub]).unwrap();
    let choice = AddChoice {
        path: report.review[0].path.clone(),
        action: AddAction::AddTo { book },
    };
    env.core.add_reviewed(&lib, &[choice]).unwrap();
    let _ = env.core.convert_library(&lib).unwrap();
    let detail = env.core.book(&lib, book).unwrap();
    assert!(detail.publisher_epub().is_some(), "setup: {detail:?}");

    assert_eq!(env.core.open_reader(&lib, book).unwrap().chapters, read);
    let file = env.core.book_file(&lib, book).unwrap();
    let text = ryn_formats::BookText::open(&file).unwrap();
    for chapter in &read {
        assert!(
            text.chapter(chapter).is_some(),
            "{file:?} has no {chapter:?}"
        );
    }
}
