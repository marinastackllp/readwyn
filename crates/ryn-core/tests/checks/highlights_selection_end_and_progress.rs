use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, HighlightColor, NewHighlight, ReaderSettings, RenderBlock};
use ryn_fixtures::books::{BookSpec, cover_jpeg};
use ryn_view::reader::highlights::highlight_selection;
use ryn_view::reader::model::ReaderModel;
use ryn_view::reader::source::Source;

const PIRANESI: BookId = BookId(7);

fn new(start: u32, end: u32) -> NewHighlight {
    NewHighlight {
        chapter: 0,
        start,
        end,
        color: HighlightColor::Yellow,
        note: None,
    }
}

#[test]
fn mut_a_selection_to_the_end_of_the_chapter_is_highlighted() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    let length = reader.chapter_lengths[0];
    assert!(length > 40, "chapter 0 has text: {length}");
    let made = env
        .core
        .create_highlight(&lib, PIRANESI, &new(length - 30, length))
        .unwrap();
    assert!(!made.text.trim().is_empty());
    let anchor = made.anchor.unwrap();
    assert!(anchor.end <= length && anchor.end > length - 30);
    assert!(
        env.core
            .create_highlight(&lib, PIRANESI, &new(length - 30, length + 1))
            .is_err()
    );
}

#[test]
fn mut_the_progress_of_a_highlight_is_its_share_of_the_chapter() {
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    let mut spec = BookSpec::new("One Chapter", "Ann Author");
    spec.chapters = vec![vec!["0123456789".repeat(10)]];
    let book = env.add_new_book(&lib, "one.epub", &spec);
    let reader = env.core.open_reader(&lib, book).unwrap();
    assert_eq!(reader.chapter_lengths, [100]);
    let made = env.core.create_highlight(&lib, book, &new(25, 40)).unwrap();
    assert_eq!(made.chapter_progress, 0.25);
}

/// Selects from the last word to the end of an empty last line, as a drag does, and gives
/// the text of the highlight.
fn highlight_to_the_last_line(after_the_text: &str) -> String {
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    let mut spec = BookSpec::new("One Chapter", "Ann Author");
    spec.chapters = vec![vec!["The lanterns go out".to_owned()]];
    spec.blocks = vec![(0, 1, after_the_text.to_owned())];
    spec.images = vec![("plate.jpg".to_owned(), cover_jpeg([200; 3], [30; 3]))];
    let book = env.add_new_book(&lib, "one.epub", &spec);
    let chapter = env.core.reader_chapter(&lib, book, 0).unwrap();
    let empty_line = chapter.blocks.iter().rev().find_map(|block| match block {
        RenderBlock::Text(text) => text.start(),
        _ => None,
    });
    let end = empty_line.unwrap() + 1;
    assert!(end > chapter.length, "the line is after the text");
    let opened = env.core.open_reader(&lib, book).unwrap();
    let mut model = ReaderModel::new(Source::Library(lib), opened, ReaderSettings::default());
    model.apply_chapter(0, false, chapter, 1);
    model.select_drag(0, None, 16, end);
    let request = model.begin_highlight(0, false).unwrap();
    let made = highlight_selection(&env.core, &request).unwrap().made;
    made.text
}

#[test]
fn a_selection_over_an_empty_last_line_highlights_its_text() {
    for lines in ["<p>&#160;</p>", "<p>&#160;</p><p>&#160;</p>"] {
        assert_eq!(highlight_to_the_last_line(lines), "out", "{lines}");
    }
}

#[test]
fn a_selection_over_a_last_picture_and_an_empty_line_highlights_its_text() {
    let lines = "<div><img src=\"../images/plate.jpg\" alt=\"\"/></div><p>&#160;</p>";
    assert_eq!(highlight_to_the_last_line(lines), "out");
}
