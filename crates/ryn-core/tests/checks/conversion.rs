//! `docs/conversion/ebook.md` section 6: Readwyn converts at import and stores both
//! files of the file group, the original file and the converted EPUB 3. The books that
//! were in the library before get a converted EPUB 3 too. A file that does not convert
//! keeps its original only (the defined fallback of section 4.2).

#[path = "../support/mod.rs"]
mod support;

use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{BookId, Format, LibraryId, Timestamp};
use ryn_fixtures::books::{BookSpec, MobiCompression};
use support::Env;

fn spec(title: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, "An Author");
    spec.chapters = vec![
        ryn_fixtures::books::paragraphs(5, 20, "word"),
        ryn_fixtures::books::paragraphs(5, 20, "other"),
    ];
    spec
}

/// A PalmDOC book: a Palm database of type `TEXtREAd` with one uncompressed text record.
fn palmdoc(title: &str, text: &str) -> Vec<u8> {
    let mut record0 = vec![0u8; 16];
    record0[0..2].copy_from_slice(&1u16.to_be_bytes());
    record0[4..8].copy_from_slice(&(text.len() as u32).to_be_bytes());
    record0[8..10].copy_from_slice(&1u16.to_be_bytes());
    record0[10..12].copy_from_slice(&4096u16.to_be_bytes());
    let records = [record0, text.as_bytes().to_vec()];
    let mut out = vec![0u8; 78];
    out[..title.len()].copy_from_slice(title.as_bytes());
    out[60..68].copy_from_slice(b"TEXtREAd");
    out[76..78].copy_from_slice(&2u16.to_be_bytes());
    let mut offset = 78 + 2 * 8 + 2;
    for (i, r) in records.iter().enumerate() {
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(i as u32 * 2).to_be_bytes());
        offset += r.len();
    }
    out.extend_from_slice(&[0, 0]);
    for r in records {
        out.extend(r);
    }
    out
}

fn write(env: &Env, name: &str, bytes: &[u8]) -> PathBuf {
    let path = env.dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn library(env: &Env) -> LibraryId {
    env.core.create_library("Library").unwrap().id
}

#[test]
fn each_book_in_an_older_format_gets_a_file_group_of_two_files_at_import() {
    let env = Env::new();
    let lib = library(&env);
    let epub2 = ryn_fixtures::books::epub(&spec("Epub Two"));
    let epub3 = ryn_convert::convert(&ryn_fixtures::books::epub(&spec("Epub Three")))
        .unwrap()
        .epub;
    let files = vec![
        write(
            &env,
            "mobi.mobi",
            &ryn_fixtures::books::mobi(&spec("Mobi"), MobiCompression::PalmDoc),
        ),
        write(&env, "epub2.epub", &epub2),
        write(&env, "oeb.zip", &ryn_fixtures::books::oeb(&spec("Oeb"))),
        write(
            &env,
            "palm.pdb",
            &palmdoc(
                "Palm Book",
                "The text of a PalmDOC book.\n\nIts second paragraph.",
            ),
        ),
        write(&env, "epub3.epub", &epub3),
        write(&env, "pdf.pdf", &ryn_fixtures::books::pdf(&spec("Pdf"))),
    ];
    let report = env.core.add_books(&lib, &files).unwrap();
    assert_eq!(report.added.len(), 6, "{report:?}");
    let groups: Vec<(Format, usize, bool)> = report
        .added
        .iter()
        .map(|&b| {
            let d = env.core.book(&lib, b).unwrap();
            let original = d
                .files
                .iter()
                .find(|f| f.converted_from.is_none())
                .unwrap()
                .format;
            (original, d.files.len(), d.row.readable)
        })
        .collect();
    assert_eq!(
        groups,
        [
            (Format::Mobi, 2, true),
            (Format::Epub, 2, true),
            (Format::Oeb, 2, true),
            (Format::Mobi, 2, true),
            // An EPUB 3 needs no conversion.
            (Format::Epub, 1, true),
            // A PDF gets a converted EPUB 3 too (`docs/conversion/pdf.md`).
            (Format::Pdf, 2, true),
        ]
    );
    for &book in report.added[..4].iter().chain(&report.added[5..]) {
        let d = env.core.book(&lib, book).unwrap();
        let converted = d.reading_epub().unwrap();
        let original = d.converted_original().unwrap();
        assert_eq!(
            converted.converted_from.as_deref(),
            Some(original.content_hash.as_str())
        );
        let bytes = std::fs::read(&converted.path).unwrap();
        assert_eq!(ryn_hash::sha256_hex(&bytes), converted.content_hash);
        assert_eq!(
            ryn_formats::epub_version(&converted.path).as_deref(),
            Some("3.0")
        );
        let input = files[report.added.iter().position(|b| *b == book).unwrap()].clone();
        assert_eq!(
            std::fs::read(&original.path).unwrap(),
            std::fs::read(input).unwrap()
        );
        let reader = env.core.open_reader(&lib, book).unwrap();
        assert!(!reader.chapters.is_empty());
    }
    // An EPUB 2 keeps its chapter paths in the converted EPUB 3, so an anchor made in one
    // file of the group is valid in the other.
    let d = env.core.book(&lib, report.added[1]).unwrap();
    let a = ryn_formats::BookText::open(&d.converted_original().unwrap().path).unwrap();
    let b = ryn_formats::BookText::open(&d.reading_epub().unwrap().path).unwrap();
    assert_eq!(a.spine(), b.spine());
    for path in a.spine() {
        assert_eq!(
            a.chapter(path).unwrap().text(),
            b.chapter(path).unwrap().text()
        );
    }
    let again = write(
        &env,
        "again.epub",
        &std::fs::read(&d.reading_epub().unwrap().path).unwrap(),
    );
    let report2 = env.core.add_books(&lib, &[again]).unwrap();
    assert_eq!(report2.duplicates.len(), 1);
}

#[test]
fn a_book_without_a_conversion_record_gets_its_file_group() {
    let mut env = Env::new();
    let lib = library(&env);
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    // A log with a MOBI book without a conversion record.
    let mobi = ryn_fixtures::books::mobi(&spec("Before"), MobiCompression::PalmDoc);
    let hash = ryn_hash::sha256_hex(&mobi);
    std::fs::create_dir_all(data.join("blobs")).unwrap();
    std::fs::write(data.join(format!("blobs/{hash}.mobi")), &mobi).unwrap();
    let blob: ryn_store::BlobRef = format!("{hash}.mobi").parse().unwrap();
    let at = Timestamp(support::START);
    let events = [
        ryn_store::Event::BookAdded {
            book: BookId(1),
            title: "Before".into(),
            authors: vec!["An Author".into()],
            added_at: at,
        },
        ryn_store::Event::FormatAdded {
            book: BookId(1),
            format: Format::Mobi,
            blob,
            size: mobi.len() as u64,
            original_name: Some("before.mobi".into()),
        },
    ];
    support::write_records(&data, at, &events);
    env.restart();
    let before = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(before.files.len(), 1);
    assert!(!before.row.readable);

    let report = env.core.convert_library(&lib).unwrap();
    assert_eq!(report.converted, [BookId(1)]);
    let after = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(after.files.len(), 2);
    assert!(after.row.readable);
    assert!(after.reading_epub().unwrap().converted_from.is_some());
    assert_eq!(env.core.convert_library(&lib).unwrap(), Default::default());
    env.restart();
    assert_eq!(env.core.book(&lib, BookId(1)).unwrap().files.len(), 2);
}

/// A PDF that a library holds from a version without PDF conversion (its record says
/// that it needs no conversion, from converter 2) gets its converted EPUB 3 when the
/// library opens.
#[test]
fn a_pdf_that_was_in_the_library_before_gets_its_file_group() {
    let mut env = Env::new();
    let lib = library(&env);
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let pdf = ryn_fixtures::books::pdf(&spec("Pdf Before"));
    let hash = ryn_hash::sha256_hex(&pdf);
    std::fs::create_dir_all(data.join("blobs")).unwrap();
    std::fs::write(data.join(format!("blobs/{hash}.pdf")), &pdf).unwrap();
    let blob: ryn_store::BlobRef = format!("{hash}.pdf").parse().unwrap();
    let at = Timestamp(support::START);
    let events = [
        ryn_store::Event::BookAdded {
            book: BookId(1),
            title: "Pdf Before".into(),
            authors: vec!["An Author".into()],
            added_at: at,
        },
        ryn_store::Event::FormatAdded {
            book: BookId(1),
            format: Format::Pdf,
            blob: blob.clone(),
            size: pdf.len() as u64,
            original_name: Some("before.pdf".into()),
        },
        ryn_store::Event::ConversionNotNeeded {
            book: BookId(1),
            source: blob,
            converter: 2,
        },
    ];
    support::write_records(&data, at, &events);
    env.restart();
    assert!(!env.core.book(&lib, BookId(1)).unwrap().row.readable);

    let report = env.core.convert_library(&lib).unwrap();
    assert_eq!(report.converted, [BookId(1)]);
    let after = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(after.files.len(), 2);
    assert!(after.row.readable);
    let epub = after.reading_epub().unwrap();
    assert!(epub.converted_from.is_some());
    let text = ryn_formats::extract_text(&epub.path, Format::Epub).unwrap();
    assert!(text.contains("word"), "{text}");
}

#[test]
fn a_file_that_does_not_convert_keeps_its_original_only() {
    let env = Env::new();
    let lib = library(&env);
    // A MOBI whose text has a compression that the converter does not know: the metadata
    // reads, the text does not. The file is not damaged, so it is added. (A count of text
    // records past the records keeps the text that the file holds, and a damaged text is
    // refused: `docs/security.md`.)
    let mut mobi = ryn_fixtures::books::mobi(&spec("Broken"), MobiCompression::None);
    let record0 = u32::from_be_bytes(mobi[78..82].try_into().unwrap()) as usize;
    mobi[record0..record0 + 2].copy_from_slice(&3u16.to_be_bytes());
    let file = write(&env, "broken.mobi", &mobi);
    let report = env.core.add_books(&lib, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    let d = env.core.book(&lib, report.added[0]).unwrap();
    assert_eq!(d.files.len(), 1, "the original stays");
    assert!(d.reading_epub().is_none());
    assert!(!d.row.readable);
    // The failure is recorded, so the library does not try again with this converter.
    assert_eq!(env.core.convert_library(&lib).unwrap(), Default::default());
}

#[test]
fn the_calibre_import_converts_the_books_in_older_formats() {
    let env = Env::new();
    let lib = env.imported();
    let books = env.core.list_books(&lib, &Default::default()).unwrap();
    assert!(!books.is_empty());
    let mut grouped = 0;
    for row in books {
        let d = env.core.book(&lib, row.id).unwrap();
        let needs = d.files.iter().any(|f| {
            f.converted_from.is_none()
                && ryn_convert::classify(&std::fs::read(&f.path).unwrap())
                    .is_ok_and(|k| k.needs_conversion())
        });
        if needs {
            assert!(
                d.reading_epub().is_some_and(|f| f.converted_from.is_some()),
                "{}",
                d.row.title
            );
            grouped += 1;
        }
    }
    assert!(grouped > 0);
}

/// An EPUB 3 needs no conversion. The check reads the file once and records its result,
/// so a later `convert_library` (each time a library is selected) reads no file.
#[test]
fn an_epub3_is_read_once_to_check_for_conversion() {
    let env = Env::new();
    let lib = library(&env);
    let epub3 = ryn_convert::convert(&ryn_fixtures::books::epub(&spec("Epub Three")))
        .unwrap()
        .epub;
    let file = write(&env, "epub3.epub", &epub3);
    let report = env.core.add_books(&lib, &[file]).unwrap();
    let book = report.added[0];
    let blob = env.core.book(&lib, book).unwrap().files[0].path.clone();
    // Without its file, a check would fail: the file does not read.
    std::fs::remove_file(&blob).unwrap();
    assert_eq!(env.core.convert_library(&lib).unwrap(), Default::default());
}

#[test]
fn an_epub3_that_was_in_the_library_before_is_checked_once() {
    let mut env = Env::new();
    let lib = library(&env);
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    // A log of a version that did not record that an EPUB 3 needs no conversion.
    let epub3 = ryn_convert::convert(&ryn_fixtures::books::epub(&spec("Before")))
        .unwrap()
        .epub;
    let hash = ryn_hash::sha256_hex(&epub3);
    std::fs::create_dir_all(data.join("blobs")).unwrap();
    let path = data.join(format!("blobs/{hash}.epub"));
    std::fs::write(&path, &epub3).unwrap();
    let blob: ryn_store::BlobRef = format!("{hash}.epub").parse().unwrap();
    let at = Timestamp(support::START);
    let events = [
        ryn_store::Event::BookAdded {
            book: BookId(1),
            title: "Before".into(),
            authors: vec!["An Author".into()],
            added_at: at,
        },
        ryn_store::Event::FormatAdded {
            book: BookId(1),
            format: Format::Epub,
            blob,
            size: epub3.len() as u64,
            original_name: Some("before.epub".into()),
        },
    ];
    support::write_records(&data, at, &events);
    env.restart();

    let records = support::record_count(&data);
    assert_eq!(env.core.convert_library(&lib).unwrap(), Default::default());
    assert_eq!(
        support::record_count(&data),
        records + 1,
        "the check is recorded"
    );
    env.restart();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(env.core.convert_library(&lib).unwrap(), Default::default());
    assert_eq!(support::record_count(&data), records + 1);
}
