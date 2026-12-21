//! The pages of a chapter far from the spread: "Go to page…" shows the page that the user
//! typed, and a bookmark row gives the page that the bookmark marks.

use super::*;
use crate::reader::bookmarks::page_text;
use crate::reader::geometry::Geometry;
use crate::reader::layout::{ChapterLayout, FragmentFont, Page};
use ryn_api::{Bookmark, ReaderBook, Timestamp};
use std::sync::Arc;

/// A measure that no layout uses: every layout of the test is complete, and the model has
/// no layout key.
struct NoMeasure;

impl Measure for NoMeasure {
    fn width(&self, text: &str, _: FragmentFont, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.5
    }
    fn metrics(&self, _: FragmentFont, size: f32) -> (f32, f32) {
        (size * 0.8, size * 0.2)
    }
    fn x_for_char(&self, _: &str, _: FragmentFont, size: f32, index: usize) -> f32 {
        index as f32 * size * 0.5
    }
    fn char_at_x(&self, text: &str, _: FragmentFont, size: f32, x: f32) -> usize {
        ((x / (size * 0.5)).round().max(0.0) as usize).min(text.chars().count())
    }
}

fn page(start: u32, end: u32) -> Arc<Page> {
    Arc::new(Page {
        lines: vec![],
        images: vec![],
        rules: vec![],
        start,
        end,
        height: 100.0,
    })
}

/// A complete chapter whose pages start at `starts` and whose text ends at `end`.
fn chapter(starts: &[u32], end: u32) -> Arc<ChapterLayout> {
    let pages = starts
        .iter()
        .enumerate()
        .map(|(i, &start)| page(start, starts.get(i + 1).copied().unwrap_or(end)))
        .collect();
    Arc::new(ChapterLayout {
        pages,
        complete: true,
    })
}

/// Chapter 2 as the counting laid it out: 5 pages. Its first page holds the chapter
/// heading and 6 characters of text, its last page the last 4 characters.
fn last_chapter() -> Arc<ChapterLayout> {
    chapter(&[0, 6, 16, 26, 36], 40)
}

/// One page in the view Pages.
fn one_page() -> Geometry {
    Geometry {
        pages: 1,
        left: 64.0,
        page_width: 772.0,
        page_height: 800.0,
        margin_x: 106.0,
        margin_top: 72.0,
        margin_bottom: 56.0,
        head_top: 40.0,
        number_top: 760.0,
        turn_buttons: true,
        scroll: false,
        view_height: 800.0,
    }
}

/// A book of three chapters, open on page 1. Chapters 0 and 1 have 10 full pages of 10
/// characters. The counting laid out every chapter and kept the page count of each; the
/// pages of the far chapter 2 went. A bookmark marks the start of the second page of
/// chapter 2 (offset 6): page 22 of the book.
fn reader() -> ReaderModel {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: (0..3).map(|c| format!("c{c}.xhtml")).collect(),
        chapter_lengths: vec![100, 100, 40],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![Bookmark {
            id: "b1".into(),
            position: ReadingPosition {
                chapter: "c2.xhtml".into(),
                offset: 6,
            },
            title: None,
            text: "The second page".into(),
            created: Timestamp(1_700_000_000),
        }],
    };
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    );
    let full: Vec<u32> = (0..10).map(|p| p * 10).collect();
    model.pages.geometry = Some(one_page());
    model.pages.layouts.insert(0, chapter(&full, 100));
    model.pages.layouts.insert(1, chapter(&full, 100));
    model.pages.counts.insert(0, 10);
    model.pages.counts.insert(1, 10);
    model.pages.counts.insert(2, 5);
    // The count of chapter 2 keeps the starts of its pages, as the counting laid them out.
    model.pages.counted.insert(
        2,
        crate::reader::model::CountedChapter {
            starts: last_chapter().pages.iter().map(|p| p.start).collect(),
            notes: vec![],
        },
    );
    assert_eq!(model.page_total(), Some(25));
    assert_eq!(model.current_page(), Some(1));
    model
}

#[test]
fn go_to_page_of_a_far_chapter_shows_the_page_that_the_user_typed() {
    let mut model = reader();
    // "Go to page…" 24: page 4 of chapter 2, which starts at offset 26.
    let (chapter_index, offset) = model.page_place(24).expect("page 24 is a page of the book");
    assert_eq!(chapter_index, 2);
    model.go_to(chapter_index, offset);
    // Chapter 2 loads and is laid out again: the same pages as when it was counted.
    model.pages.layouts.insert(2, last_chapter());
    model.update_spread_layouts(one_page(), &NoMeasure);

    assert!(
        model.place.target.is_none(),
        "the place of the jump is found"
    );
    assert_eq!(
        model.current_page(),
        Some(24),
        "\"Go to page…\" 24 shows p. {:?}: the place of a page of a far chapter is \
         guessed from its share of the chapter's text (offset {offset}), not taken from \
         the start of the page",
        model.current_page()
    );
}

#[test]
fn a_bookmark_row_of_a_far_chapter_gives_the_page_that_the_bookmark_marks() {
    let mut model = reader();
    // While chapter 2 is near, the row gives the page of the bookmark: p. 22.
    model.pages.layouts.insert(2, last_chapter());
    assert_eq!(
        model.bookmark_rows()[0].page,
        page_text(Some(22), false),
        "the row of a laid-out chapter gives the page of the bookmark"
    );
    // The reader drops the pages of a far chapter and keeps its count.
    model.pages.layouts.remove(&2);
    assert_eq!(model.page_total(), Some(25));
    assert_eq!(
        model.bookmark_rows()[0].page,
        page_text(Some(22), false),
        "the Bookmarks tab gives the bookmark on p. 22 another page: the page of a \
         place in a far chapter is guessed from its share of the chapter's text"
    );
}
