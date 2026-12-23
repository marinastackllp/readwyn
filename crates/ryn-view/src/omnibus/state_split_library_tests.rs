//! "Split into books…", then a switch of the library while the contents are read: the
//! split sheet does not open over the other library.

use super::*;
use crate::state::Screen;
use ryn_api::{BookDetail, BookOrigin, BookVoice, Format, SplitEntry, Timestamp};
use std::collections::BTreeMap;

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec!["J. R. R. Tolkien".into()],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

fn detail(row: BookRow) -> BookDetail {
    BookDetail {
        spine: None,
        file_spine: false,
        narrated: false,
        row,
        description: None,
        publisher: None,
        pubdate: None,
        identifiers: BTreeMap::new(),
        genres: vec![],
        tags: vec![],
        page_count: None,
        page_count_estimated: false,
        word_count: None,
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files: vec![],
        extra: BTreeMap::new(),
        voice: BookVoice {
            automatic: None,
            source: None,
            chosen: None,
        },
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: BookOrigin::Added,
        time_left_seconds: None,
        comic: None,
        section: Default::default(),
    }
}

/// The contents of the omnibus of the library "Fiction": three novels.
fn omnibus_outline() -> SplitOutline {
    let entry = |label: &str, words_before: u64| SplitEntry {
        label: label.into(),
        depth: 0,
        words_before,
        splittable: true,
        front_page: false,
    };
    SplitOutline {
        entries: vec![
            entry("The Fellowship of the Ring", 0),
            entry("The Two Towers", 180_000),
            entry("The Return of the King", 330_000),
        ],
        words: 480_000,
        words_per_page: 250,
    }
}

#[test]
fn the_split_sheet_does_not_open_over_another_library() {
    let fiction = LibraryId("fiction".into());
    let classics = LibraryId("classics".into());
    let mut state = ViewState::default();
    state.library.current = Some(fiction.clone());
    state.screen = Screen::Book;
    state.book.selected = Some(BookId(5));
    state.book.detail = Some(detail(row(5, "The Lord of the Rings")));

    // "Split into books…" of the book screen: the window reads the contents of book 5 of
    // "Fiction" ("Reading the contents" shows).
    let asked = state
        .open_split_request()
        .expect("an Admin can split a readable EPUB");
    assert_eq!(asked.library, fiction);
    assert_eq!(asked.book, BookId(5));

    // ⌘2 while the contents are read: the window shows the library "Classics".
    let _ = state.choose_library(classics.clone());
    assert_eq!(state.library.current, Some(classics));
    assert_eq!(state.screen, Screen::Library);

    // The contents of book 5 of "Fiction" come back.
    let form = state.apply_open_split(omnibus_outline(), &asked);

    // The adapter (`LibraryWindow::split_now`) sends the request of this form with the
    // current library, "Classics": book 5 of "Classics" is split, and with "Remove the
    // source book" it goes, with its highlights, progress, and reads.
    let request = form.as_ref().and_then(|f| f.request().ok());
    assert!(
        form.is_none(),
        "the reply of \"Split into books…\" for book 5 of \"Fiction\" came after the switch \
         to \"Classics\", and the split sheet opened anyway: \"Split\" sends {request:?} with \
         the library \"Classics\", so it splits (and with \"Remove the source book\" removes) \
         book 5 of \"Classics\", an unrelated book"
    );
}
