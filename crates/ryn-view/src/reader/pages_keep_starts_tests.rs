//! The reader keeps the page starts of a book for a later session when its count of the
//! whole book ends (a decision of the owner of 2026-12-02): if only the book page gives
//! them to the backend, a session that quits from the reader keeps none, and the Highlights
//! tab of the next session gives an estimate.

use super::*;
use crate::reader::layout::Spacing;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use ryn_api::{ReaderBook, ReaderSettings, RenderBlock, RenderChapter};

const WORDS: &str = "word word word word";
const CHAPTERS: u32 = 3;
const LENGTH: u32 = 80;
const SOURCE: &str = "keep-starts";
const BOOK: u64 = 4_242_033;

fn open(private: bool) -> ReaderModel {
    ReaderModel::open(
        Source::Library(LibraryId(SOURCE.into())),
        ReaderBook {
            book: BookId(BOOK),
            title: "A book counted in full".into(),
            chapters: (0..CHAPTERS).map(|c| format!("c{c}.xhtml")).collect(),
            chapter_lengths: vec![LENGTH; CHAPTERS as usize],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
            opened_from_device: None,
        },
        ReaderSettings::default(),
        private,
    )
}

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

fn count(reader: &mut ReaderModel, chapters: u32) {
    for c in 0..chapters {
        reader.apply_chapter(c, true, chapter(c), 1);
        reader.lay_out(c, Need::All, None, &FakeMeasure);
    }
}

#[test]
fn the_reader_keeps_the_page_starts_once_the_whole_book_is_counted() {
    let mut reader = open(false);
    reader.use_layout_key(key(100.0));
    count(&mut reader, CHAPTERS - 1);
    assert_eq!(
        reader.page_starts_to_keep(),
        None,
        "a chapter has no count yet"
    );
    count(&mut reader, CHAPTERS);
    let (target, starts) = reader
        .page_starts_to_keep()
        .expect("the starts of the whole book");
    assert_eq!(target.library, LibraryId(SOURCE.into()));
    assert_eq!(target.book, BookId(BOOK));
    assert_eq!(starts.lengths, vec![LENGTH; CHAPTERS as usize]);
    assert!(
        starts.chapters.iter().all(Option::is_some),
        "each chapter has its starts: {starts:?}"
    );
    assert_eq!(
        reader.page_starts_to_keep(),
        None,
        "the same starts go once"
    );

    // A narrower window: one word on each line, more pages. The new layout counts again,
    // and its starts go too.
    reader.use_layout_key(key(25.0));
    assert_eq!(reader.page_starts_to_keep(), None, "the new layout counts");
    count(&mut reader, CHAPTERS);
    let (_, narrow) = reader
        .page_starts_to_keep()
        .expect("the starts of the new layout");
    assert_ne!(narrow, starts);
}

#[test]
fn a_private_reading_keeps_no_page_starts() {
    let mut reader = open(true);
    reader.use_layout_key(key(100.0));
    count(&mut reader, CHAPTERS);
    assert!(!reader.counts_missing());
    assert_eq!(reader.page_starts_to_keep(), None);
}
