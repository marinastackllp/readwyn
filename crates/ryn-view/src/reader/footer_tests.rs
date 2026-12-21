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

/// Two chapter files: chapter 0 of 4 pages of 10 characters, laid out, and chapter 1 of 2
/// pages. Pages 1 to 4 of the book are chapter 0, pages 5 and 6 chapter 1.
fn counted(toc: Vec<TocEntry>) -> ReaderModel {
    let mut model = model(2);
    model.doc.book.toc = toc;
    model.pages.layouts.insert(0, layout(4, true));
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 2);
    model
}

#[test]
fn the_chapter_ends_at_the_next_entry_of_the_table_of_contents() {
    // Entries at the start of chapter 0, at offset 25 of it (page 3), and at chapter 1.
    let mut model = counted(vec![entry(0, 0), entry(0, 25), entry(1, 0)]);
    model.place.spread.page = 1;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("1 page left in chapter"),
        "page 2: page 3 holds the end of the entry"
    );
    model.place.spread.page = 2;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("Last page in chapter"),
        "page 3 holds the start of the next entry"
    );
    model.place.spread.page = 3;
    assert_eq!(
        model.pages_left(),
        Some(PagesLeft {
            pages: 0,
            book: false
        }),
        "page 4 is the last page of the chapter file, and chapter 1 is the next entry"
    );
}

#[test]
fn a_book_without_a_table_of_contents_ends_the_chapter_with_its_file() {
    let mut model = counted(vec![]);
    model.place.spread.page = 1;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("2 pages left in chapter")
    );
}

#[test]
fn a_chapter_that_runs_to_the_end_of_the_book_names_the_book() {
    // A book whose table of contents has one entry: the chapter ends with the book.
    let mut model = counted(vec![entry(0, 0)]);
    model.place.spread.page = 1;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("4 pages left in book")
    );
    // After the last entry.
    let mut model = counted(vec![entry(0, 0), entry(0, 15)]);
    model.place.spread.page = 2;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("3 pages left in book")
    );
}

#[test]
fn the_pages_left_wait_for_the_pages_of_the_end_of_the_chapter() {
    // The next entry is inside chapter 1, which is not counted yet.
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
fn the_footer_leaves_the_pages_left_to_the_player_bar_while_listening() {
    let mut model = counted(vec![]);
    model.place.spread.page = 1;
    model.listen.open = true;
    // `ReaderListening.dc.html`: the bar has its own time left, at the speed of the voice.
    assert_eq!(model.footer_end_text(false), None);
    // The offer of a voice shows no time left: the footer keeps its pages left.
    model.listen.offer = Some(crate::listen::reader::ListenOffer::NoVoices);
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("2 pages left in chapter")
    );
    model.listen.close();
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("2 pages left in chapter")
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

/// A chapter of `pages` pages of 10 characters each.
fn layout(pages: usize, complete: bool) -> Arc<ChapterLayout> {
    let page = |p: u32| {
        Arc::new(Page {
            lines: vec![],
            images: vec![],
            rules: vec![],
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
    model.doc.book.position = Some(ReadingPosition {
        chapter: "c1.xhtml".into(),
        offset: 25,
    });
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 3);
    // Chapter 1 is not laid out: its 3 pages share its 100 characters, and offset 25 is
    // in the first third.
    assert_eq!(model.saved_page(), Some(5));
    // Laid out, offset 25 is on page 2 of chapter 1: page 7 of the book.
    model.pages.layouts.insert(1, layout(3, true));
    assert_eq!(model.saved_page(), Some(7));
}

#[test]
fn the_end_of_the_footer_line_follows_the_reading() {
    let mut model = model(2);
    model.pages.layouts.insert(0, layout(4, false));
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 2);
    model.place.spread.page = 1;
    // A kept place of a search: the page goes to the right.
    assert_eq!(model.footer_end_text(true).as_deref(), Some("p. 2 of 6"));
    // A plain reading: the pages left in the chapter.
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("2 pages left in chapter")
    );
    // Private reading names the saved place.
    model.doc.private = true;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("Nothing is saved")
    );
    // A file names what is not saved.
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
    model.place.target = None;
    assert_eq!(model.back_item(), None);
    model.place.back_to = Some((1, 50));
    let percent = model.percent_at(1, 50);
    let back = model.back_item();
    let place = model.place_text(&model.page_counts(), 1, 50, percent as f32);
    assert_eq!(
        back,
        Some(BackItem {
            place: place.clone(),
            share: share_at(&model.doc.book.chapter_lengths, 1, 50),
        })
    );
    assert_eq!(back.map(|b| b.label()), Some(format!("Back to {place}")));
    model.place.target = Some(3);
    assert_eq!(model.back_item(), None);
}

/// After a search jump, the reader drops the pages of the chapter of the kept place. The
/// way back still names a page, from the page counts, not "Back to 0%".
#[test]
fn back_to_names_the_page_of_a_kept_place_whose_pages_are_dropped() {
    let mut model = model(2);
    model.place.target = None;
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 2);
    model.place.back_to = Some((1, 50));
    assert!(!model.pages.layouts.contains_key(&1));
    let back = model.back_item();
    assert_eq!(back.map(|b| b.label()).as_deref(), Some("Back to p. 6"));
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

/// The item "Back to …" names its place as a page, as the live status of the search does,
/// also when the layout of its chapter went.
#[test]
fn back_to_names_a_page_also_when_its_chapter_is_not_laid_out() {
    let mut model = model(2);
    model.place.target = None;
    model.place.back_to = Some((1, 50));
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 2);
    // Chapter 1 is not laid out: offset 50 of its 100 characters is on its second page.
    assert_eq!(
        model.back_item().map(|b| b.label()).as_deref(),
        Some("Back to p. 6")
    );
    // Laid out, the page is exact.
    model.pages.layouts.insert(1, layout(10, true));
    assert_eq!(
        model.back_item().map(|b| b.label()).as_deref(),
        Some("Back to p. 10")
    );
}

/// A search can move the page before the counting of the pages ends. The pages of a chapter
/// are laid out from its start, so a layout that is not complete yet gives the exact page
/// of an offset before its end, and "Back to …" names a page, not a percent.
#[test]
fn back_to_names_the_page_of_a_layout_that_is_not_complete_yet() {
    let mut model = model(2);
    model.place.target = None;
    model.place.back_to = Some((0, 25));
    model.pages.layouts.insert(0, layout(4, false));
    assert_eq!(
        model.back_item().map(|b| b.label()).as_deref(),
        Some("Back to p. 3")
    );
    // An offset after the end of the layout has no exact page: without a count, a percent.
    model.place.back_to = Some((0, 60));
    let percent = model.percent_at(0, 60);
    assert_eq!(
        model.back_item().map(|b| b.label()),
        Some(format!("Back to {percent}%"))
    );
}
