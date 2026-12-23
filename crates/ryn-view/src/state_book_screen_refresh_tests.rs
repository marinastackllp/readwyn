//! A change on the book screen that takes the book out of the filters of the list keeps the
//! book screen on its book: it never shows "Loading…" for good.

use super::*;
use crate::library::actions::RefreshReply;
use ryn_api::{Format, ReadingStatus, StatusFilter, Timestamp};

fn row(id: u64, status: Option<ReadingStatus>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec![],
        series: None,
        status,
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

fn reply(rows: Vec<BookRow>) -> RefreshReply {
    RefreshReply {
        rows,
        facets: Facets::default(),
        query_facets: Facets::default(),
        notebook_counts: None,
        offline: vec![],
    }
}

#[test]
fn a_status_change_on_the_book_screen_keeps_its_book() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    // The library shows the tab "Currently reading".
    state.library.query.filter.status = Some(StatusFilter::Is(ReadingStatus::CurrentlyReading));
    let asked = state.refresh_request().expect("a library is open");
    state.apply_refresh(
        reply(vec![
            row(1, Some(ReadingStatus::CurrentlyReading)),
            row(2, Some(ReadingStatus::CurrentlyReading)),
        ]),
        asked.generation,
    );

    // The reader opens book 1, and marks it Read on the book screen. The front end
    // (`LibraryWindow::change_book`) stores the status, then reloads the list
    // (`refresh`): the book is no longer on the tab "Currently reading".
    state.open_book(BookId(1));
    assert_eq!(state.screen, Screen::Book);
    let asked = state.refresh_request().expect("a library is open");
    let follow_up = state.apply_refresh(
        reply(vec![row(2, Some(ReadingStatus::CurrentlyReading))]),
        asked.generation,
    );

    // The book screen draws its body only for the selected book; otherwise it draws
    // "Loading…" (`LibraryWindow::render_book`). Nothing loads the book again.
    assert!(
        state.screen != Screen::Book || state.book.selected == Some(BookId(1)),
        "the window still shows the book screen, but no book is selected \
         (selected: {:?}): the book screen shows \"Loading…\" for good after a change that \
         took the book out of the filters of the list",
        state.book.selected
    );
    if state.screen == Screen::Book {
        assert_eq!(
            follow_up.load_detail,
            Some(BookId(1)),
            "the book screen stays, but the refresh does not load its book again"
        );
    }
}

#[test]
fn a_book_taken_out_of_the_3d_library_survives_a_refresh() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    // The list of the library has a search: it shows only book 1.
    state.library.query.filter.text = Some("Austen".into());
    let asked = state.refresh_request().expect("a library is open");
    state.apply_refresh(reply(vec![row(1, None)]), asked.generation);

    // In the 3D library, which shows every book, the reader takes out book 7 and its book
    // screen opens (`ViewState::open_book_from_3d`).
    state.open_book_from_3d(BookId(7));
    assert_eq!(state.screen, Screen::Book);

    // The reader gives the book a rating: the front end stores it and reloads the list.
    let asked = state.refresh_request().expect("a library is open");
    let follow_up = state.apply_refresh(reply(vec![row(1, None)]), asked.generation);

    assert!(
        state.screen != Screen::Book || state.book.selected == Some(BookId(7)),
        "the book screen of a book from the 3D library loses its book at the next \
         refresh (selected: {:?}): it shows \"Loading…\" for good",
        state.book.selected
    );
    if state.screen == Screen::Book {
        assert_eq!(
            follow_up.load_detail,
            Some(BookId(7)),
            "the book screen stays, but the refresh does not load its book again"
        );
    }
}
