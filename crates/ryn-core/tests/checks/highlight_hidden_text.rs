//! A highlight made in the reader stores, as its text, only the text that the reader
//! shows between its ends: not an element with the attribute `hidden`, and not the
//! readings (`rt`) of ruby. The Notebook, the copy, and the export show the highlight text.
//! The context of a highlight ("Show context") is the text that the page shows around it,
//! without that hidden text too.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{Annotation, BookId, HighlightColor, LibraryId, NewHighlight};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

fn add(env: &Env, lib: &LibraryId, name: &str, spec: &BookSpec) -> BookId {
    add_file(env, lib, name, &books::epub(spec))
}

fn add_file(env: &Env, lib: &LibraryId, name: &str, epub: &[u8]) -> BookId {
    let path = env.file(name, epub);
    let report = env.core.add_books(lib, &[path]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    report.added[0]
}

/// The EPUB of `spec` with the package version 3.0. The library reads an EPUB 3 as it is,
/// so the test reads the markup of `spec` with no conversion (the conversion of an EPUB 2
/// keeps the attribute `hidden` too, from converter 4: `docs/conversion/ebook.md`).
fn epub3(spec: &BookSpec) -> Vec<u8> {
    use std::io::{Read, Write};
    let mut source = zip::ZipArchive::new(std::io::Cursor::new(books::epub(spec))).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        let name = entry.name().to_owned();
        let method = entry.compression();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        if name.ends_with(".opf") {
            bytes = String::from_utf8(bytes)
                .unwrap()
                .replacen("version=\"2.0\"", "version=\"3.0\"", 1)
                .into_bytes();
        }
        out.start_file(
            name,
            zip::write::SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        out.write_all(&bytes).unwrap();
    }
    out.finish().unwrap().into_inner()
}

/// The canonical range of `from` (its first character) to the end of `to`, as a drag in
/// the reader from the word `from` to the word `to` selects it.
fn drag(text: &str, from: &str, to: &str) -> std::ops::Range<u32> {
    let chars = |byte: usize| text[..byte].chars().count() as u32;
    let start = text.find(from).expect("the first word is in the chapter");
    let end = text.find(to).expect("the last word is in the chapter") + to.len();
    chars(start)..chars(end)
}

/// Highlights the drag from `from` to `to` in chapter 0 of `book`. It returns the stored
/// highlight text and the text that the page shows in that range.
fn highlight(env: &Env, lib: &LibraryId, book: BookId, from: &str, to: &str) -> (String, String) {
    let reader = env.core.open_reader(lib, book).unwrap();
    let detail = env.core.book(lib, book).unwrap();
    let epub = detail.reading_epub().unwrap().path.clone();
    let text = ryn_formats::BookText::open(&epub)
        .unwrap()
        .chapter(&reader.chapters[0])
        .unwrap()
        .text();
    let range = drag(&text, from, to);
    let chapter = env.core.reader_chapter(lib, book, 0).unwrap();
    let shown = ryn_api::reading_place::range_text(&chapter, range.clone());
    let made = env
        .core
        .create_highlight(
            lib,
            book,
            &NewHighlight {
                chapter: 0,
                start: range.start,
                end: range.end,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
    env.core.close_reader(lib, book).unwrap();
    (made.text, shown)
}

#[test]
fn a_hidden_footnote_is_not_part_of_the_highlight_text() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let mut spec = BookSpec::new("The Lighthouse", "Anna Berg");
    spec.markup = true;
    spec.chapters = vec![vec![
        "The keeper climbed the stairs at dusk.<a epub:type=\"noteref\" href=\"#n1\" id=\"r1\">1</a>"
            .to_owned(),
        "He lit the lamp and watched the ships pass in the dark.".to_owned(),
    ]];
    // A note that the markup hides (the attribute `hidden`) stands between the two
    // paragraphs. The reader hides it and opens it in a popover from its reference. A
    // footnote `aside` is shown text: the reader prints it (`docs/reading/reader.md`, "Links and
    // footnotes").
    spec.blocks = vec![(
        0,
        1,
        "<div hidden=\"hidden\" id=\"n1\"><p>The secret footnote about the old lens.</p></div>"
            .to_owned(),
    )];
    let book = add_file(&env, &lib, "lighthouse.epub", &epub3(&spec));
    let (stored, shown) = highlight(&env, &lib, book, "climbed", "watched");
    assert!(
        !shown.contains("secret footnote"),
        "precondition: the page does not show the footnote: {shown:?}"
    );
    assert!(
        !stored.contains("secret footnote"),
        "the highlight from \"climbed\" to \"watched\" stores the hidden footnote as part of \
         its text, so the Notebook and the export show it: {stored:?}"
    );
}

#[test]
fn the_readings_of_ruby_are_not_part_of_the_highlight_text() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let mut spec = BookSpec::new("東京の朝", "Anna Berg");
    spec.language = "ja".to_owned();
    spec.markup = true;
    spec.chapters = vec![vec![
        "朝、私は<ruby>東京<rt>とうきょう</rt></ruby>へ<ruby>行<rt>い</rt></ruby>きました。"
            .to_owned(),
    ]];
    let book = add(&env, &lib, "tokyo.epub", &spec);
    let (stored, shown) = highlight(&env, &lib, book, "東京", "きました");
    assert_eq!(
        shown, "東京へ行きました",
        "precondition: the page shows the words without their readings"
    );
    assert_eq!(
        stored, "東京へ行きました",
        "the highlight stores the readings of the ruby (rt), which the reader does not show, \
         inside its text"
    );
}

/// Highlights the word `word` in chapter 0 of `book`, as a drag over it in the reader
/// selects it, and returns the stored highlight.
fn highlight_word(env: &Env, lib: &LibraryId, book: BookId, word: &str) -> Annotation {
    let reader = env.core.open_reader(lib, book).unwrap();
    let detail = env.core.book(lib, book).unwrap();
    let epub = detail.reading_epub().unwrap().path.clone();
    let text = ryn_formats::BookText::open(&epub)
        .unwrap()
        .chapter(&reader.chapters[0])
        .unwrap()
        .text();
    let range = drag(&text, word, word);
    let made = env
        .core
        .create_highlight(
            lib,
            book,
            &NewHighlight {
                chapter: 0,
                start: range.start,
                end: range.end,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
    env.core.close_reader(lib, book).unwrap();
    made
}

#[test]
fn the_context_of_a_highlight_has_no_readings_of_ruby() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let mut spec = BookSpec::new("東京の朝", "Anna Berg");
    spec.language = "ja".to_owned();
    spec.markup = true;
    spec.chapters = vec![vec![
        "朝、私は<ruby>東京<rt>とうきょう</rt></ruby>へ<ruby>行<rt>い</rt></ruby>きました。"
            .to_owned(),
    ]];
    let book = add(&env, &lib, "tokyo.epub", &spec);
    let made = highlight_word(&env, &lib, book, "きました");
    assert_eq!(made.text, "きました", "precondition: the highlight text");
    let context = made
        .context
        .expect("a highlight of the reader has a context");
    assert!(
        !context.before.contains("とうきょう") && !context.before.contains("行い"),
        "\"Show context\" of the highlight \"きました\" shows the readings of the ruby, which \
         the page does not show: {:?}",
        context.before
    );
    assert!(
        context.before.ends_with("東京へ行"),
        "the context before the highlight is the text that the page shows: {:?}",
        context.before
    );
}

#[test]
fn the_context_of_a_highlight_has_no_hidden_footnote() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let mut spec = BookSpec::new("The Lighthouse", "Anna Berg");
    spec.markup = true;
    spec.chapters = vec![vec![
        "The keeper climbed the stairs at dusk.<a epub:type=\"noteref\" href=\"#n1\" id=\"r1\">1</a>"
            .to_owned(),
        "He lit the lamp and watched the ships pass in the dark.".to_owned(),
    ]];
    // A note that the markup hides (the attribute `hidden`) stands between the two
    // paragraphs. The reader hides it and opens it in a popover from its reference. A
    // footnote `aside` is shown text: the reader prints it (`docs/reading/reader.md`, "Links and
    // footnotes").
    spec.blocks = vec![(
        0,
        1,
        "<div hidden=\"hidden\" id=\"n1\"><p>The secret footnote about the old lens.</p></div>"
            .to_owned(),
    )];
    let book = add_file(&env, &lib, "lighthouse.epub", &epub3(&spec));
    let made = highlight_word(&env, &lib, book, "watched");
    let context = made
        .context
        .expect("a highlight of the reader has a context");
    assert!(
        !context.before.contains("secret footnote"),
        "\"Show context\" of the highlight \"watched\" shows the hidden footnote as the \
         paragraph before it, in the place of the paragraph that the page shows there: {:?}",
        context.before
    );
    assert!(
        context.before.contains("climbed the stairs"),
        "the paragraph before the highlight on the page is not in the context: {:?}",
        context.before
    );
}
