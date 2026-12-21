//! The last layout of a book: the Highlights tab of the book page gives the page of a
//! highlight in the layout that the reader used last (`book::highlights::ReaderLayoutPages`).
//! A layout that the reader takes again becomes the last layout, also if its counts were
//! remembered from before.

use super::*;
use crate::reader::layout::Spacing;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use ryn_api::{ReaderBook, ReaderSettings, RenderBlock, RenderChapter};

const WORDS: &str = "word word word word";
const CHAPTERS: u32 = 3;
const LENGTH: u32 = 80;
const SOURCE: &str = "last-layout";
const BOOK: u64 = 4_242_032;

fn open() -> ReaderModel {
    open_book(BOOK)
}

fn open_book(book: u64) -> ReaderModel {
    ReaderModel::new(
        Source::Library(LibraryId(SOURCE.into())),
        ReaderBook {
            book: BookId(book),
            title: "A book in two layouts".into(),
            chapters: (0..CHAPTERS).map(|c| format!("c{c}.xhtml")).collect(),
            chapter_lengths: vec![LENGTH; CHAPTERS as usize],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
            opened_from_device: None,
        },
        ReaderSettings::default(),
    )
}

/// The `FakeMeasure` layout of the layout tests, `width` px wide.
fn key(width: f32) -> LayoutKey {
    LayoutKey {
        width,
        height: 60.0,
        family: "Literata",
        font_size: 10.0,
        line_spacing: 1.5,
        spacing: Spacing {
            letter: 0.0,
            word: 0.0,
        },
        fonts: 0,
    }
}

fn chapter(index: u32) -> RenderChapter {
    RenderChapter {
        index,
        path: format!("c{index}.xhtml"),
        blocks: (0..4u32)
            .map(|i| RenderBlock::Text(paragraph(WORDS, i * 20)))
            .collect(),
        length: LENGTH,
        ..Default::default()
    }
}

/// The page counts of the last layout of the book, by chapter.
fn last_counts() -> Vec<Option<usize>> {
    let (lengths, counted) = remembered::last(SOURCE, BOOK).expect("a last layout");
    (0..lengths.len() as u32)
        .map(|c| counted.get(&c).map(|k| k.starts.len()))
        .collect()
}

#[test]
fn the_layout_that_the_reader_takes_again_is_the_last_layout_of_the_book() {
    let mut reader = open();
    reader.use_layout_key(key(100.0));
    for c in 0..CHAPTERS {
        reader.apply_chapter(c, true, chapter(c), 1);
        reader.lay_out(c, Need::All, None, &FakeMeasure);
    }
    assert_eq!(last_counts(), vec![Some(1); CHAPTERS as usize]);

    // A wider window: the new layout has no count yet, and it is the last layout.
    reader.use_layout_key(key(140.0));
    assert_eq!(
        last_counts(),
        vec![None; CHAPTERS as usize],
        "the last layout is the one that the reader uses now, before it counts"
    );

    // The window goes back to its width: the remembered counts of that layout come back,
    // and that layout is the last layout again.
    reader.use_layout_key(key(100.0));
    assert_eq!(
        last_counts(),
        vec![Some(1); CHAPTERS as usize],
        "the layout that the reader shows again is the last layout of the book"
    );
}

/// The captures of many screens in one process start each screen as a new process: no
/// remembered count of an earlier screen gives a book its page numbers at once.
#[test]
fn after_forget_no_book_has_a_remembered_layout() {
    const FORGOTTEN: u64 = BOOK + 1;
    let mut reader = open_book(FORGOTTEN);
    reader.use_layout_key(key(100.0));
    for c in 0..CHAPTERS {
        reader.apply_chapter(c, true, chapter(c), 1);
        reader.lay_out(c, Need::All, None, &FakeMeasure);
    }
    assert!(remembered::last(SOURCE, FORGOTTEN).is_some());

    remembered::forget();

    assert!(remembered::last(SOURCE, FORGOTTEN).is_none());
}
