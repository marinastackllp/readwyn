//! `docs/devices/kobo.md`, "Versions of a book on the device": a sync reads the `version` of the
//! package of each book on the device (`2.0` or `3.0`) and maps highlight positions through
//! the library file of that version.
//!
//! - Case 1: the library has the file of that version. The book's file group has the
//!   EPUB 2 original and the converted EPUB 3, so a KEPUB made from either maps through
//!   the file it was made from, and both give each highlight at the same text.
//! - Case 2: the library does not have the file of that version. The chapters are matched
//!   by their text, and the offsets carry over only through the text that both chapters
//!   share at their start or at their end (`docs/features.md` row 10).
//!
//! "Send to device" sends a KEPUB made from the converted EPUB 3.

#[path = "../support/mod.rs"]
mod support;

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{BookDetail, BookId, HighlightColor, LibraryId, NewHighlight, SyncDirection};
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use support::Env;

const TITLE: &str = "Arrakis";
const AUTHOR: &str = "Frank Herbert";

fn spec() -> BookSpec {
    let mut spec = BookSpec::new(TITLE, AUTHOR);
    spec.chapters = vec![
        vec![
            "The first paragraph of the book. It has two sentences.".into(),
            "I must not fear. Fear is the mind-killer.".into(),
            "Fear is the little-death that brings total obliteration.".into(),
            "I will face my fear. I will permit it to pass over me.".into(),
        ],
        vec![
            "Chapter two begins in the desert.".into(),
            "The spice must flow. The worms guard it.".into(),
        ],
    ];
    spec
}

/// The quotes of the highlights: `(chapter file, text)`.
const QUOTES: [(&str, &str); 3] = [
    ("text/chapter1.xhtml", "Fear is the mind-killer."),
    ("text/chapter1.xhtml", "I will face my fear."),
    ("text/chapter2.xhtml", "The spice must flow."),
];

fn library_with(env: &Env, bytes: &[u8]) -> (LibraryId, BookDetail) {
    let lib = env.core.create_library("Library").unwrap().id;
    let file = env.dir.path().join("book.epub");
    std::fs::write(&file, bytes).unwrap();
    let report = env.core.add_books(&lib, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    let detail = env.core.book(&lib, report.added[0]).unwrap();
    (lib, detail)
}

fn kepub_of(path: &Path) -> Vec<u8> {
    ryn_kobo::kepubify::convert(path).unwrap()
}

/// The span position of `quote` in a chapter of a KEPUB: start and end span and offset.
fn span_range(kepub: &Path, chapter: &str, quote: &str) -> ((String, u32), (String, u32)) {
    let book = ryn_formats::BookText::open(kepub).unwrap();
    let path = book
        .spine()
        .iter()
        .find(|p| p.ends_with(chapter.rsplit('/').next().unwrap()))
        .unwrap_or_else(|| panic!("{chapter} in {:?}", book.spine()))
        .clone();
    let text = book.chapter(&path).unwrap();
    let all = text.text();
    let at = all
        .find(quote)
        .unwrap_or_else(|| panic!("{quote:?} in {all:?}"));
    let start = all[..at].chars().count();
    let end = start + quote.chars().count();
    let (a, ao) = text.span_position(start, false).unwrap();
    let (b, bo) = text.span_position(end, true).unwrap();
    ((a, ao as u32), (b, bo as u32))
}

/// A device that holds `kepub` with a highlight at each quote. `chapters` maps the
/// quote's chapter file to the file of the KEPUB.
fn device_with(
    env: &Env,
    kepub: &[u8],
    quotes: &[(&str, &str)],
    chapter_of: &dyn Fn(&str) -> String,
) {
    let mut book = KoboBook::new(
        &format!("Books/{AUTHOR} - {TITLE}.kepub.epub"),
        TITLE,
        AUTHOR,
    );
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(kepub.to_vec());
    let file = env.dir.path().join("device-copy.kepub.epub");
    std::fs::write(&file, kepub).unwrap();
    // Every chapter of the KEPUB, as the Kobo lists them once it opened the book.
    let spine = ryn_formats::BookText::open(&file).unwrap();
    book.chapters = spine
        .spine()
        .iter()
        .map(|p| (p.trim_start_matches("OEBPS/").to_owned(), None))
        .collect();
    for (n, (chapter, quote)) in quotes.iter().enumerate() {
        let file_chapter = chapter_of(chapter);
        let mut h = KoboHighlight::new(&format!("h{n}"), &file_chapter, quote, None);
        let (start, end) = span_range(&file, &file_chapter, quote);
        h.start = Some(start);
        h.end = Some(end);
        book.highlights.push(h);
    }
    write_device(&env.kobo(), &[book]);
}

/// A placed highlight: the chapter, the start and end, and the text there.
type Place = (String, u32, u32, String);

fn placed(env: &Env, lib: &LibraryId, book: BookId) -> Vec<(String, Option<Place>)> {
    let detail = env.core.book(lib, book).unwrap();
    let reading = ryn_formats::BookText::open(&detail.reading_epub().unwrap().path).unwrap();
    let group = detail.file_group_hashes();
    let mut out: Vec<_> = detail
        .annotations
        .iter()
        .map(|a| {
            let placed = a.anchor.as_ref().and_then(|anchor| {
                let chapter = reading.chapter(&anchor.chapter)?;
                let range =
                    ryn_formats::place_in_group(chapter, &group, anchor, &a.text).range()?;
                Some((
                    anchor.chapter.clone(),
                    range.start as u32,
                    range.end as u32,
                    chapter.slice(range),
                ))
            });
            (a.id.clone(), placed)
        })
        .collect();
    out.sort();
    out
}

#[test]
fn a_kepub_of_the_epub2_and_one_of_the_epub3_place_each_highlight_at_the_same_text() {
    let mut results = Vec::new();
    for variant in ["EPUB 2 original", "converted EPUB 3"] {
        let env = Env::new();
        let (lib, detail) = library_with(&env, &ryn_fixtures::books::epub(&spec()));
        assert_eq!(detail.files.len(), 2, "the file group has two files");
        let original = detail.converted_original().unwrap().clone();
        let converted = detail.reading_epub().unwrap().clone();
        let from = if variant == "EPUB 2 original" {
            &original
        } else {
            &converted
        };
        let kepub = kepub_of(&from.path);
        let kepub_file = env.dir.path().join("k.kepub.epub");
        std::fs::write(&kepub_file, &kepub).unwrap();
        let version = ryn_formats::epub_version(&kepub_file).unwrap();
        assert_eq!(
            version.starts_with('2'),
            variant == "EPUB 2 original",
            "{version}"
        );
        device_with(&env, &kepub, &QUOTES, &|c| c.to_owned());
        env.sync(&lib, SyncDirection::FromDevice);
        let detail = env.core.book(&lib, detail.row.id).unwrap();
        assert_eq!(detail.annotations.len(), QUOTES.len());
        // Case 1: the positions map through the library file of the device book's
        // version, so the anchor records that file.
        for a in &detail.annotations {
            let anchor = a.anchor.as_ref().unwrap();
            assert_eq!(anchor.book_hash, from.content_hash, "{variant}");
        }
        let places = placed(&env, &lib, detail.row.id);
        for ((_, place), (_, quote)) in places.iter().zip(QUOTES) {
            assert_eq!(place.as_ref().unwrap().3, quote, "{variant}");
        }
        results.push(places);
    }
    assert_eq!(
        results[0], results[1],
        "both versions give the same anchors"
    );
}

/// Another edition of the book as an EPUB 2: the chapter files have other names, and
/// chapter 1 has one more paragraph in its middle.
fn other_edition() -> Vec<u8> {
    let mut spec = spec();
    spec.chapters[0].insert(2, "A paragraph that only this edition has.".into());
    let epub = ryn_fixtures::books::epub(&spec);
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        let name = f.name().replace("text/chapter", "Text/part");
        let mut data = Vec::new();
        f.read_to_end(&mut data).unwrap();
        if name.ends_with(".opf") || name.ends_with(".ncx") {
            data = String::from_utf8(data)
                .unwrap()
                .replace("text/chapter", "Text/part")
                .into_bytes();
        }
        let method = if name == "mimetype" {
            zip::CompressionMethod::Stored
        } else {
            zip::CompressionMethod::Deflated
        };
        out.start_file(
            name,
            zip::write::SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        out.write_all(&data).unwrap();
    }
    out.finish().unwrap().into_inner()
}

fn epub3_only_library(env: &Env) -> (LibraryId, BookDetail) {
    let epub2 = ryn_fixtures::books::epub(&spec());
    let epub3 = ryn_convert::convert(&epub2).unwrap().epub;
    let (lib, detail) = library_with(env, &epub3);
    assert_eq!(detail.files.len(), 1, "an EPUB 3 needs no conversion");
    (lib, detail)
}

fn edition_kepub(env: &Env) -> (PathBuf, Vec<u8>) {
    let path = env.dir.path().join("edition.epub");
    std::fs::write(&path, other_edition()).unwrap();
    let kepub = kepub_of(&path);
    (path, kepub)
}

#[test]
fn without_the_file_of_the_device_version_the_chapters_match_by_their_text() {
    let env = Env::new();
    let (lib, detail) = epub3_only_library(&env);
    let (_, kepub) = edition_kepub(&env);
    let quotes = [
        // In the text that chapter 1 of both editions shares at its start.
        ("text/chapter1.xhtml", "Fear is the mind-killer."),
        // In the paragraph that only the device's edition has.
        ("text/chapter1.xhtml", "only this edition has."),
        // In the text that both share at the end.
        ("text/chapter1.xhtml", "I will face my fear."),
        // Chapter 2 is the same in both.
        ("text/chapter2.xhtml", "The spice must flow."),
    ];
    let rename = |c: &str| c.replace("text/chapter", "Text/part");
    device_with(&env, &kepub, &quotes, &rename);
    env.sync(&lib, SyncDirection::FromDevice);
    let places = placed(&env, &lib, detail.row.id);
    assert_eq!(places.len(), 4);
    let texts: Vec<Option<&str>> = places
        .iter()
        .map(|(_, p)| p.as_ref().map(|p| p.3.as_str()))
        .collect();
    assert_eq!(
        texts,
        [
            Some("Fear is the mind-killer."),
            None,
            Some("I will face my fear."),
            Some("The spice must flow."),
        ]
    );
    for (_, place) in places.iter().flatten_places() {
        assert!(place.0.starts_with("OEBPS/text/chapter"), "{}", place.0);
    }
}

trait FlattenPlaces<'a> {
    fn flatten_places(self) -> Vec<(&'a String, &'a Place)>;
}

impl<'a, I> FlattenPlaces<'a> for I
where
    I: Iterator<Item = &'a (String, Option<Place>)>,
{
    fn flatten_places(self) -> Vec<(&'a String, &'a Place)> {
        self.filter_map(|(id, p)| p.as_ref().map(|p| (id, p)))
            .collect()
    }
}

/// The `Bookmark` rows on the device: start and end container path and offset, and text.
fn device_rows(env: &Env) -> Vec<(String, u32, String, u32, String)> {
    let conn = rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT StartContainerPath, StartOffset, EndContainerPath, EndOffset, Text, ContentID
             FROM Bookmark ORDER BY Text",
        )
        .unwrap();
    stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, u32>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, u32>(3)?,
            r.get::<_, String>(4)?,
        ))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

fn text_at(
    kepub: &Path,
    chapter: &str,
    row: &(String, u32, String, u32, String),
) -> Option<String> {
    let book = ryn_formats::BookText::open(kepub).unwrap();
    let path = book.spine().iter().find(|p| p.ends_with(chapter))?.clone();
    let text = book.chapter(&path)?;
    let id = |c: &str| c.trim_start_matches("span#").replace("\\.", ".");
    let from = text.position_in_element(&id(&row.0), row.1 as usize)?;
    let to = text.position_in_element(&id(&row.2), row.3 as usize)?;
    Some(text.slice(from..to))
}

fn mac_highlight(env: &Env, lib: &LibraryId, book: BookId, index: u32, quote: &str) {
    let reader = env.core.open_reader(lib, book).unwrap();
    let detail = env.core.book(lib, book).unwrap();
    let text = ryn_formats::BookText::open(&detail.reading_epub().unwrap().path).unwrap();
    let chapter = text
        .chapter(&reader.chapters[index as usize])
        .unwrap()
        .text();
    let at = chapter.find(quote).unwrap();
    let start = chapter[..at].chars().count() as u32;
    env.core
        .create_highlight(
            lib,
            book,
            &NewHighlight {
                chapter: index,
                start,
                end: start + quote.chars().count() as u32,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
}

#[test]
fn a_mac_highlight_goes_to_an_epub2_kepub_through_the_epub2_file() {
    let env = Env::new();
    let (lib, detail) = library_with(&env, &ryn_fixtures::books::epub(&spec()));
    let book = detail.row.id;
    mac_highlight(&env, &lib, book, 0, "I will face my fear.");
    // The highlight is anchored in the converted EPUB 3; the device has a KEPUB of the
    // EPUB 2 original (case 1).
    let original = detail.converted_original().unwrap();
    let kepub = kepub_of(&original.path);
    device_with(&env, &kepub, &[], &|c| c.to_owned());
    env.sync(&lib, SyncDirection::ToDevice);
    let rows = device_rows(&env);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let file = env
        .kobo()
        .join(format!("Books/{AUTHOR} - {TITLE}.kepub.epub"));
    assert_eq!(
        text_at(&file, "chapter1.xhtml", &rows[0]).as_deref(),
        Some("I will face my fear.")
    );
}

#[test]
fn a_mac_highlight_goes_to_another_edition_through_the_chapter_with_its_text() {
    let env = Env::new();
    let (lib, detail) = epub3_only_library(&env);
    let book = detail.row.id;
    mac_highlight(&env, &lib, book, 0, "I will face my fear.");
    // Case 2: the device has a KEPUB of another edition, an EPUB 2 with other file names.
    let (_, kepub) = edition_kepub(&env);
    device_with(&env, &kepub, &[], &|c| c.to_owned());
    env.sync(&lib, SyncDirection::ToDevice);
    let rows = device_rows(&env);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let file = env
        .kobo()
        .join(format!("Books/{AUTHOR} - {TITLE}.kepub.epub"));
    assert_eq!(
        text_at(&file, "part1.xhtml", &rows[0]).as_deref(),
        Some("I will face my fear.")
    );
}

#[test]
fn send_to_device_sends_a_kepub_of_the_converted_epub3() {
    let env = Env::new();
    let (lib, detail) = library_with(&env, &ryn_fixtures::books::epub(&spec()));
    write_device(&env.kobo(), &[]);
    let report = env.core.send_to_device(&lib, &[detail.row.id]).unwrap();
    assert_eq!(report.copied, [detail.row.id]);
    let sent = std::fs::read(
        env.kobo()
            .join(format!("Books/{AUTHOR} - {TITLE}.kepub.epub")),
    )
    .unwrap();
    let converted = detail.reading_epub().unwrap();
    assert!(converted.converted_from.is_some());
    // The KEPUB has the details of the library in its package document.
    assert_eq!(
        support::entries_but_package(&sent),
        support::entries_but_package(&kepub_of(&converted.path))
    );
    let file = env.dir.path().join("sent.kepub.epub");
    std::fs::write(&file, &sent).unwrap();
    assert_eq!(ryn_formats::epub_version(&file).as_deref(), Some("3.0"));
}
