use std::sync::Arc;

use ryn_api::{BookId, LibraryId, ReaderBook, ReaderSettings};

use super::super::layout::{ChapterLayout, Page};
use super::super::model::CountedChapter;
use super::super::source::Source;
use super::*;

fn entry(title: &str, depth: u32) -> TocEntry {
    TocEntry {
        title: title.into(),
        depth,
        chapter: 0,
        offset: 0,
    }
}

fn toc() -> Vec<TocEntry> {
    vec![
        entry("Prelude", 0),
        entry("Book I · Miss Brooke", 0),
        entry("Chapter I", 1),
        entry("Book II · Old and Young", 0),
        entry("Chapter XIX", 1),
        entry("Chapter XX", 1),
        entry("A section", 2),
        entry("Finale", 0),
    ]
}

fn shown(rows: &[ContentsRow]) -> Vec<(usize, u32, Option<bool>, bool)> {
    rows.iter()
        .map(|r| (r.entry, r.depth, r.branch, r.current))
        .collect()
}

#[test]
fn the_tree_shows_the_entries_of_the_open_branches() {
    let toc = toc();
    let closed = contents_rows(&toc, Some(5), &HashSet::new(), "");
    assert_eq!(
        shown(&closed),
        [
            (0, 0, None, false),
            (1, 0, Some(false), false),
            (3, 0, Some(false), false),
            (7, 0, None, false),
        ]
    );
    let open: HashSet<usize> = [3].into();
    let rows = contents_rows(&toc, Some(5), &open, "");
    assert_eq!(
        shown(&rows),
        [
            (0, 0, None, false),
            (1, 0, Some(false), false),
            (3, 0, Some(true), false),
            (4, 1, None, false),
            (5, 1, Some(false), true),
            (7, 0, None, false),
        ]
    );
}

#[test]
fn a_query_finds_entries_at_any_depth() {
    let toc = toc();
    let rows = contents_rows(&toc, Some(5), &HashSet::new(), "chapter x");
    assert_eq!(shown(&rows), [(4, 0, None, false), (5, 0, None, true)]);
    let rows = contents_rows(&toc, None, &HashSet::new(), "  BOOK ");
    assert_eq!(rows.iter().map(|r| r.entry).collect::<Vec<_>>(), [1, 3]);
    assert!(contents_rows(&toc, None, &HashSet::new(), "nothing").is_empty());
}

#[test]
fn the_row_of_the_reading_place_says_so() {
    assert_eq!(
        page_text(Some(193), true).as_deref(),
        Some("193 · you are here")
    );
    assert_eq!(page_text(Some(5), false).as_deref(), Some("5"));
    assert_eq!(page_text(None, true).as_deref(), Some("you are here"));
    assert_eq!(page_text(None, false), None);
}

fn model(toc: Vec<TocEntry>) -> ReaderModel {
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        ReaderBook {
            opened_from_device: None,
            book: BookId(1),
            title: "Book".into(),
            chapters: vec!["one".into(), "two".into()],
            chapter_lengths: vec![100, 200],
            toc,
            position: None,
            language: None,
            bookmarks: vec![],
        },
        ReaderSettings::default(),
    )
}

fn entry_at(chapter: u32, offset: u32) -> TocEntry {
    TocEntry {
        title: "An entry".into(),
        depth: 0,
        chapter,
        offset,
    }
}

#[test]
fn an_entry_gives_its_place() {
    let model = model(vec![entry_at(0, 0), entry_at(1, 20)]);
    assert_eq!(model.entry_place(1), Some((1, 20)));
    assert_eq!(model.entry_place(2), None);
}

#[test]
fn the_target_comes_before_the_offset_that_shows() {
    let mut model = model(vec![entry_at(0, 0), entry_at(0, 50)]);
    assert_eq!(model.current_entry(Some(10)), Some(0));
    assert_eq!(model.current_entry(Some(60)), Some(1));
    // Without an offset, the place is the start of the chapter.
    assert_eq!(model.current_entry(None), Some(0));
    model.place.target = Some(70);
    assert_eq!(model.current_entry(Some(10)), Some(1));
}

#[test]
fn the_page_is_exact_in_a_chapter_that_is_laid_out() {
    let mut model = model(vec![]);
    model.pages.layouts.insert(
        1,
        Arc::new(ChapterLayout {
            pages: vec![
                Arc::new(Page::default()),
                Arc::new(Page {
                    start: 150,
                    ..Page::default()
                }),
            ],
            complete: true,
        }),
    );
    let counts = [Some(2), Some(2)];
    assert_eq!(model.page_of(&counts, 1, 160), Some(4));
}

/// The counting keeps the start of each page of a chapter whose pages the reader drops:
/// the page of a far place is exact, for a row of Contents, of Bookmarks, "Back to …",
/// and "Go to page…".
#[test]
fn the_page_is_exact_in_a_far_chapter_that_the_counting_laid_out() {
    let mut model = model(vec![]);
    let counts = [Some(2), Some(4)];
    model.pages.counts.insert(0, 2);
    model.pages.counts.insert(1, 4);
    // The text of the chapter is not spread evenly over its pages: an estimate from its
    // length would give p. 3 for offset 15 and p. 6 for offset 150.
    model.pages.counted.insert(
        1,
        CountedChapter {
            starts: vec![0, 10, 20, 90],
            notes: vec![],
        },
    );
    assert_eq!(model.page_of(&counts, 1, 5), Some(3));
    assert_eq!(model.page_of(&counts, 1, 15), Some(4));
    assert_eq!(model.page_of(&counts, 1, 50), Some(5));
    assert_eq!(model.page_of(&counts, 1, 95), Some(6));
    assert_eq!(model.page_place(5), Some((1, 20)));
    assert_eq!(model.page_place(6), Some((1, 90)));
}

#[test]
fn the_page_is_estimated_in_a_chapter_that_is_not_laid_out() {
    let mut model = model(vec![]);
    let counts = [Some(2), Some(4)];
    assert_eq!(model.page_of(&counts, 1, 100), Some(5));
    // A layout in part gives no exact page.
    model.pages.layouts.insert(
        1,
        Arc::new(ChapterLayout {
            pages: vec![Arc::new(Page::default())],
            complete: false,
        }),
    );
    assert_eq!(model.page_of(&counts, 1, 100), Some(5));
    assert_eq!(model.page_of(&[None, Some(4)], 1, 100), None);
}

#[test]
fn the_panel_opens_the_branches_above_the_reading_place() {
    let at = |title: &str, depth: u32, chapter: u32, offset: u32| TocEntry {
        title: title.into(),
        depth,
        chapter,
        offset,
    };
    let mut model = model(vec![
        at("Book I", 0, 0, 0),
        at("Chapter I", 1, 0, 10),
        at("A section", 2, 0, 20),
        at("Book II", 0, 1, 0),
    ]);
    model.place.target = Some(25);
    let mut open = model.opening_branches();
    open.sort_unstable();
    assert_eq!(open, vec![0, 1]);
    model.place.spread.chapter = 1;
    model.place.target = Some(0);
    assert!(model.opening_branches().is_empty());
    assert!(self::model(vec![]).opening_branches().is_empty());
}

/// Typing in "Find a chapter" filters the chapters and says how many entries it finds, the
/// first, and the key that reaches them.
#[test]
fn the_filter_says_what_it_finds() {
    let toc = toc();
    assert_eq!(spoken_filter(&toc, ""), None);
    assert_eq!(spoken_filter(&toc, "  "), None);
    assert_eq!(
        spoken_filter(&toc, "finale").as_deref(),
        Some("1 chapter: Finale. Down goes to it.")
    );
    assert_eq!(
        spoken_filter(&toc, "chapter").as_deref(),
        Some("3 chapters, the first: Chapter I. Down goes to them.")
    );
    assert_eq!(
        spoken_filter(&toc, "nothing like this").as_deref(),
        Some("No chapter has this name")
    );
}
