use super::*;
use crate::state::Screen;
use ryn_api::{
    BookDetail, BookOrigin, BookVoice, Format, Level, LinkState, SplitEntry, Target, Timestamp,
};
use std::collections::BTreeMap;

fn row(id: u64, formats: Vec<Format>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec!["Ann".into()],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
        formats,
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

fn state_with_books() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    state.library.rows = vec![
        row(1, vec![Format::Epub]),
        row(2, vec![Format::Epub]),
        row(3, vec![Format::Cbz]),
    ];
    state
}

fn guest(state: &mut ViewState) {
    state.server.connection.target = Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    state.server.connection.state = LinkState::Connected;
    state.server.connection.level = Some(Level::Guest);
}

fn outline(splittable: bool) -> SplitOutline {
    SplitOutline {
        entries: vec![SplitEntry {
            label: "Prelude".into(),
            depth: 0,
            words_before: 0,
            splittable,
            front_page: false,
        }],
        words: 1000,
        words_per_page: 250,
    }
}

fn asked() -> OpenSplitRequest {
    OpenSplitRequest {
        library: LibraryId("home".into()),
        book: BookId(1),
        title: "Middlemarch".into(),
        authors: vec!["George Eliot".into()],
    }
}

fn merge_request(remove_books: bool) -> MergeRequest {
    MergeRequest {
        books: vec![BookId(1), BookId(2)],
        title: "Two".into(),
        authors: vec![],
        series: None,
        cover: None,
        cover_pages: true,
        remove_books,
    }
}

#[test]
fn a_merge_needs_an_admin_and_two_shown_readable_books_without_a_comic() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    assert!(state.open_merge_request().is_none());
    state.selection.toggle(BookId(2));
    let (target, rows) = state.open_merge_request().unwrap();
    assert_eq!(target.library, LibraryId("home".into()));
    assert_eq!(target.books, vec![BookId(1), BookId(2)]);
    assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), target.books);
    assert_eq!(state.selected_rows_count(), 2);

    state.selection.toggle(BookId(3));
    assert!(!state.selection_merges());
    assert!(state.open_merge_request().is_none());
    state.selection.toggle(BookId(3));

    state.library.rows[1].readable = false;
    assert!(state.open_merge_request().is_none());
    state.library.rows[1].readable = true;

    state.library.extras.only_offline = true;
    state.library.offline.insert(BookId(1));
    assert_eq!(state.selected_rows_count(), 1);
    assert!(state.open_merge_request().is_none());
    state.library.extras.only_offline = false;

    guest(&mut state);
    assert!(state.open_merge_request().is_none());
}

#[test]
fn a_merge_that_removes_its_books_ends_the_selection_at_once() {
    let mut state = state_with_books();
    state.selection.toggle(BookId(1));
    state.begin_merge_now(&merge_request(false));
    assert!(state.selection.contains(BookId(1)));
    state.begin_merge_now(&merge_request(true));
    assert!(!state.selection.contains(BookId(1)));
}

#[test]
fn the_toast_of_a_merge_names_the_count_and_the_title() {
    let mut state = ViewState::default();
    state.apply_merge_now(2, "Two Novels");
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Merged 2 books into “Two Novels”.")
    );
    assert!(!state.notices.is_error);
}

#[test]
fn a_split_needs_an_admin_and_a_readable_book_that_is_not_a_comic() {
    let mut state = state_with_books();
    assert!(state.open_split_request().is_none());
    state.book.detail = Some(detail(row(1, vec![Format::Epub])));
    let request = state.open_split_request().unwrap();
    assert_eq!(request.library, LibraryId("home".into()));
    assert_eq!(request.book, BookId(1));
    assert_eq!(request.title, "Book 1");
    assert_eq!(request.authors, ["Ann"]);

    if let Some(detail) = &mut state.book.detail {
        detail.row.readable = false;
    }
    assert!(state.open_split_request().is_none());
    if let Some(detail) = &mut state.book.detail {
        detail.row.readable = true;
        detail.comic = Some(ryn_api::ComicFacts {
            pages: 24,
            page: 1,
            direction: ryn_api::ReadingDirection::LeftToRight,
        });
    }
    assert!(state.open_split_request().is_none());
    if let Some(detail) = &mut state.book.detail {
        detail.comic = None;
    }

    guest(&mut state);
    assert!(state.open_split_request().is_none());
}

#[test]
fn a_book_without_an_entry_to_split_at_opens_no_sheet_and_shows_an_error() {
    let mut state = ViewState::default();
    state.library.current = Some(asked().library);
    assert!(state.apply_open_split(outline(false), &asked()).is_none());
    assert_eq!(
        state.notices.message.as_deref(),
        Some("This book has no contents entry to split at.")
    );
    assert!(state.notices.is_error);
}

#[test]
fn a_book_with_an_entry_to_split_at_gives_the_form() {
    let mut state = ViewState::default();
    state.library.current = Some(asked().library);
    let form = state.apply_open_split(outline(true), &asked()).unwrap();
    assert_eq!(form.book, BookId(1));
    assert_eq!(form.library, asked().library);
    assert_eq!(form.heading, "Middlemarch · George Eliot");
    assert_eq!(state.notices.message, None);
}

#[test]
fn the_toast_of_a_split_names_the_count_and_the_window_leaves_a_removed_book() {
    let mut state = ViewState::default();
    let report = SplitReport {
        books: vec![BookId(7), BookId(8)],
    };
    assert!(!state.apply_split_now(report.clone(), "Middlemarch", false));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Made 2 books from “Middlemarch”.")
    );
    assert!(state.apply_split_now(report, "Middlemarch", true));
}

/// "Merge with other books…" of the "…" menu of a book (`EpubMergeStart.dc.html`): the
/// library shows with this book selected, and the selection bar shows the hint while it
/// is the only selected book. A second book gives the bar of the selection.
#[test]
fn merge_with_other_books_selects_the_book_and_the_bar_gives_the_hint() {
    let mut state = state_with_books();
    state.screen = Screen::Book;
    assert!(!state.merge_with_others(), "no book shows");
    state.book.detail = Some(detail(row(1, vec![Format::Epub])));
    assert!(state.merge_with_others());
    assert_eq!(state.selected_books(), [BookId(1)]);
    // The window then shows the library.
    state.go(Screen::Library);
    assert_eq!(state.selection_bar_count(), Some(1));
    assert!(state.selection_shows_merge_hint());
    assert_eq!(
        crate::many::merge_hint(true),
        "⌘-click more books, then … › Merge into one book…"
    );
    assert_eq!(
        crate::many::merge_hint(false),
        "Ctrl+click more books, then … › Merge into one book…"
    );

    // A second book: the bar of the selection, without the hint.
    state.selection.toggle(BookId(2));
    assert_eq!(state.selection_bar_count(), Some(2));
    assert!(!state.selection_shows_merge_hint());
    assert!(state.open_merge_request().is_some());
    // Back to one book: the selection of one book has no bar again.
    state.selection.toggle(BookId(2));
    assert_eq!(state.selection_bar_count(), None);

    // Clear ends it.
    assert!(state.merge_with_others());
    state.selection.clear();
    assert_eq!(state.selection_bar_count(), None);
    assert!(!state.selection_shows_merge_hint());

    // A comic, a book without an EPUB, and a Guest device: nothing changes.
    state.book.detail = Some(detail(row(3, vec![Format::Cbz])));
    if let Some(detail) = &mut state.book.detail {
        detail.comic = Some(ryn_api::ComicFacts {
            pages: 24,
            page: 1,
            direction: ryn_api::ReadingDirection::LeftToRight,
        });
    }
    assert!(!state.merge_with_others());
    let mut unreadable = row(2, vec![Format::Pdf]);
    unreadable.readable = false;
    state.book.detail = Some(detail(unreadable));
    assert!(!state.merge_with_others());
    state.book.detail = Some(detail(row(1, vec![Format::Epub])));
    guest(&mut state);
    assert!(!state.merge_with_others());
    assert!(state.selection.is_empty());
}
