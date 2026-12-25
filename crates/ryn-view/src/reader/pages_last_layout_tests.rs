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
        scroll: false,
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

fn last_counts() -> Vec<Option<usize>> {
    let (key, counted) = remembered::last(SOURCE, BOOK).expect("a last layout");
    (0..key.lengths.len() as u32)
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

    reader.use_layout_key(key(140.0));
    assert_eq!(
        last_counts(),
        vec![None; CHAPTERS as usize],
        "the last layout is the one that the reader uses now, before it counts"
    );

    reader.use_layout_key(key(100.0));
    assert_eq!(
        last_counts(),
        vec![Some(1); CHAPTERS as usize],
        "the layout that the reader shows again is the last layout of the book"
    );
}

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
