use std::path::PathBuf;
use std::sync::Arc;

use super::*;
use crate::reader::layout::{ChapterLayout, Page};
use crate::reader::source::{OutsideFile, Source};
use ryn_api::{BookId, FileId, LibraryId, ReaderBook, ReaderSettings, ReadingPosition, TocEntry};

#[test]
fn the_footer_names_the_pages_left_in_the_chapter() {
    let left = |pages, book| pages_left_text(PagesLeft { pages, book });
    assert_eq!(left(12, false).as_deref(), Some("12 pages left in chapter"));
    assert_eq!(left(1, false).as_deref(), Some("1 page left in chapter"));
    assert_eq!(left(0, false).as_deref(), Some("Last page in chapter"));
    assert_eq!(left(340, true).as_deref(), Some("340 pages left in book"));
    assert_eq!(
        left(1204, true).as_deref(),
        Some("1,204 pages left in book")
    );
    assert_eq!(left(1, true).as_deref(), Some("1 page left in book"));
    assert_eq!(left(0, true), None);
}

fn entry(chapter: u32, offset: u32) -> TocEntry {
    TocEntry {
        title: format!("Entry {chapter}.{offset}"),
        depth: 0,
        chapter,
        offset,
    }
}

pub(super) fn counted(toc: Vec<TocEntry>) -> ReaderModel {
    let mut model = model(2);
    model.doc.book.toc = toc;
    model.pages.layouts.insert(0, layout(4, true));
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 2);
    model
}

#[test]
fn the_chapter_ends_at_the_next_entry_of_the_table_of_contents_or_with_its_file() {
    let inside = [entry(0, 0), entry(0, 25), entry(1, 0)];
    let at_a_page = [entry(0, 0), entry(0, 20), entry(1, 0)];
    let cases: [(&[TocEntry], usize, &str, &str); 6] = [
        (
            &inside,
            2,
            "1 page left in chapter",
            "page 3 holds the end of the entry",
        ),
        (
            &inside,
            3,
            "Last page in chapter",
            "page 3 holds the start of the next entry",
        ),
        (
            &inside,
            4,
            "Last page in chapter",
            "the next entry starts the next file",
        ),
        (
            &at_a_page,
            1,
            "1 page left in chapter",
            "the next entry starts page 3",
        ),
        (
            &at_a_page,
            3,
            "1 page left in chapter",
            "the entry of page 3 goes on to page 4",
        ),
        (
            &[],
            2,
            "2 pages left in chapter",
            "no entry: the file has 4 pages",
        ),
    ];
    for (toc, page, left, why) in cases {
        let mut model = counted(toc.to_vec());
        model.place.spread.page = page - 1;
        assert_eq!(
            model.footer_end_text(false).as_deref(),
            Some(left),
            "page {page}: {why}"
        );
    }
}

#[test]
fn a_chapter_that_runs_to_the_end_of_the_book_names_the_book() {
    let mut model = counted(vec![entry(0, 0)]);
    model.place.spread.page = 1;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("4 pages left in book")
    );
    let mut model = counted(vec![entry(0, 0), entry(0, 15)]);
    model.place.spread.page = 2;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("3 pages left in book")
    );
}

#[test]
fn the_pages_left_wait_for_the_pages_of_the_end_of_the_chapter() {
    let mut model = counted(vec![entry(0, 0), entry(1, 15)]);
    model.pages.counts.remove(&1);
    model.place.spread.page = 1;
    assert_eq!(model.footer_end_text(false), None);
    model.pages.counts.insert(1, 2);
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("3 pages left in chapter"),
        "offset 14 of chapter 1 is on page 5, its first page"
    );
}

#[test]
fn the_last_spread_of_the_book_shows_no_pages_left() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(4, true));
    model.pages.counts.insert(0, 4);
    model.place.spread.page = 2;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("1 page left in book")
    );
    model.place.spread.page = 3;
    assert!(model.at_last_spread());
    assert_eq!(model.footer_end_text(false), None);
}

#[test]
fn private_reading_names_the_saved_place() {
    assert_eq!(
        saved_place_text(true, Some(196)),
        "Your saved place stays at p. 196"
    );
    assert_eq!(
        saved_place_text(true, None),
        "Your saved place stays where it was"
    );
    assert_eq!(saved_place_text(false, None), "Nothing is saved");
}

fn book(chapters: usize) -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: (0..chapters).map(|c| format!("c{c}.xhtml")).collect(),
        chapter_lengths: vec![100; chapters],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    }
}

fn model(chapters: usize) -> ReaderModel {
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book(chapters),
        ReaderSettings::default(),
    )
}

fn layout(pages: usize, complete: bool) -> Arc<ChapterLayout> {
    let page = |p: u32| {
        Arc::new(Page {
            lines: vec![],
            images: vec![],
            rules: vec![],
            marks: Vec::new(),
            start: p * 10,
            end: (p + 1) * 10,
            height: 100.0,
        })
    };
    Arc::new(ChapterLayout {
        pages: (0..pages as u32).map(page).collect(),
        complete,
    })
}

#[test]
fn the_saved_page_is_exact_in_a_laid_out_chapter_and_estimated_elsewhere() {
    let mut model = model(2);
    assert_eq!(model.saved_page(), None);
    model.doc.book.position = Some(ReadingPosition::new("c1.xhtml".into(), 25));
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 3);
    assert_eq!(model.saved_page(), Some(5));
    model.pages.layouts.insert(1, layout(3, true));
    assert_eq!(model.saved_page(), Some(7));
}

#[test]
fn the_end_of_the_footer_names_a_kept_page_before_the_words_of_a_reading_that_saves_nothing() {
    let mut model = model(2);
    model.pages.layouts.insert(0, layout(4, false));
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 2);
    model.place.spread.page = 1;
    assert_eq!(model.footer_end_text(true).as_deref(), Some("p. 2 of 6"));
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("2 pages left in chapter")
    );
    model.doc.private = true;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("Nothing is saved")
    );
    model.doc.file = Some(OutsideFile::new(
        FileId(1),
        PathBuf::from("/c/book.epub"),
        vec![],
    ));
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("Your place is not saved")
    );
}

#[test]
fn the_footer_floors_the_percent() {
    assert_eq!(footer_percent(0.0), 0);
    assert_eq!(footer_percent(0.429), 42);
    assert_eq!(footer_percent(0.999), 99);
    assert_eq!(footer_percent(1.0), 100);
}

#[test]
fn back_to_shows_the_kept_place_once_no_place_waits() {
    let mut model = model(2);
    model.place.held.wait_for(None);
    assert_eq!(model.back_item(), None);
    model.place.back_to = Some((1, 50).into());
    let back = model.back_item().expect("the kept place");
    assert_eq!(back.label(), "Back to 75%", "150 of 200 characters");
    assert_eq!((back.place.as_str(), back.share), ("75%", 0.75));
    model.place.held.wait_for(Some(3));
    assert_eq!(model.back_item(), None);
}

#[test]
fn only_the_first_spread_of_the_book_is_first() {
    let mut model = model(2);
    model.place.spread.chapter = 0;
    model.place.spread.page = 0;
    assert!(model.at_first_spread());
    model.place.spread.page = 1;
    assert!(!model.at_first_spread());
    model.place.spread.chapter = 1;
    model.place.spread.page = 0;
    assert!(!model.at_first_spread());
}

#[test]
fn the_end_of_the_footer_shows_the_address_of_a_web_link_under_the_pointer_or_the_focus() {
    let mut model = counted(vec![]);
    model.place.spread.page = 1;
    model.place.link_address = Some("https://example.com/tides".to_owned());
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("https://example.com/tides")
    );
    assert_eq!(
        model.footer_end_text(true).as_deref(),
        Some("https://example.com/tides"),
        "the address wins over the page of a kept place while it shows"
    );
    model.place.link_address = None;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("2 pages left in chapter")
    );
}

#[test]
fn back_to_names_a_page_also_when_its_chapter_is_not_laid_out() {
    let mut model = model(2);
    model.place.held.wait_for(None);
    model.place.back_to = Some((1, 50).into());
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 2);
    assert_eq!(
        model.back_item().map(|b| b.label()).as_deref(),
        Some("Back to p. 6")
    );
    model.pages.layouts.insert(1, layout(10, true));
    assert_eq!(
        model.back_item().map(|b| b.label()).as_deref(),
        Some("Back to p. 10")
    );
}

#[test]
fn back_to_names_the_page_of_a_layout_that_is_not_complete_yet() {
    let mut model = model(2);
    model.place.held.wait_for(None);
    model.place.back_to = Some((0, 25).into());
    model.pages.layouts.insert(0, layout(4, false));
    assert_eq!(
        model.back_item().map(|b| b.label()).as_deref(),
        Some("Back to p. 3")
    );
    model.place.back_to = Some((0, 60).into());
    assert_eq!(
        model.back_item().map(|b| b.label()).as_deref(),
        Some("Back to 30%"),
        "the 4 pages end at character 40 of 200"
    );
}
