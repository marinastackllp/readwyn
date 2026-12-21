use std::path::PathBuf;

use ryn_api::{
    BookDetail, BookId, BookRow, Facets, LibraryId, SeriesGroup, SeriesPage, SeriesPlace,
};

use crate::book::tests::middlemarch;
use crate::state::ViewState;

fn library() -> LibraryId {
    LibraryId("a".into())
}

/// A row of library "a" with a title, authors, and a cover.
fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec!["Anthony Trollope".into()],
        cover_path: Some(PathBuf::from(format!("/covers/{id}.jpg"))),
        thumb_path: Some(PathBuf::from(format!("/covers/{id}-thumb.jpg"))),
        ..middlemarch().row
    }
}

/// The detail of the book of `row`.
fn detail_of(row: &BookRow) -> BookDetail {
    let mut detail = middlemarch();
    detail.row = row.clone();
    detail
}

/// A state of library "a" whose list holds `rows`.
fn listing(rows: Vec<BookRow>) -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.set_rows(rows, Facets::default());
    state
}

/// Loads the detail of `book` through a request, as the front end does.
fn load(state: &mut ViewState, book: BookId, detail: BookDetail) {
    let asked = state.detail_request(book).expect("a library is open");
    state.apply_book_detail(&asked, Some(detail));
}

#[test]
fn book_screen_has_title_and_cover_before_the_detail() {
    let warden = row(7, "The Warden");
    let mut state = listing(vec![row(3, "Barchester Towers"), warden.clone()]);
    state.open_book(BookId(7));
    assert!(state.book.detail.is_none());
    let opening = state.opening_row().expect("the list has the book");
    assert_eq!(opening.title, "The Warden");
    assert_eq!(opening.authors, vec!["Anthony Trollope".to_owned()]);
    assert_eq!(opening.cover_path, warden.cover_path);
    assert_eq!(opening.thumb_path, warden.thumb_path);

    load(&mut state, BookId(7), detail_of(&warden));
    assert_eq!(
        state.book.detail.as_ref().map(|d| d.row.id),
        Some(BookId(7))
    );
    assert_eq!(state.opening_row(), None);
}

#[test]
fn a_book_inside_a_group_of_a_series_is_found() {
    let mut head = row(1, "The Warden");
    head.series_group = Some(Box::new(SeriesGroup {
        name: "Barsetshire".into(),
        rows: vec![row(1, "The Warden"), row(2, "Barchester Towers")],
        size: None,
        read: None,
    }));
    let mut state = listing(vec![head]);
    state.open_book(BookId(2));
    assert_eq!(
        state.opening_row().map(|r| r.title.as_str()),
        Some("Barchester Towers")
    );
}

#[test]
fn a_book_of_the_page_of_a_series_outside_the_list_is_found() {
    let mut state = listing(vec![row(1, "The Warden")]);
    state.series.page = Some(SeriesPage {
        name: "Barsetshire".into(),
        places: vec![
            SeriesPlace::Book {
                number: 1.0,
                row: row(1, "The Warden"),
                finished: false,
            },
            SeriesPlace::Missing { from: 2, to: 2 },
            SeriesPlace::Book {
                number: 3.0,
                row: row(9, "Doctor Thorne"),
                finished: false,
            },
        ],
        ..SeriesPage::default()
    });
    state.open_book_from_series(BookId(9));
    let opening = state.opening_row().expect("the page has the book");
    assert_eq!(opening.title, "Doctor Thorne");
    assert_eq!(opening.cover_path, Some(PathBuf::from("/covers/9.jpg")));
}

#[test]
fn the_detail_of_the_book_before_does_not_hide_the_row_of_the_next_book() {
    let first = row(1, "The Warden");
    let mut state = listing(vec![first.clone(), row(2, "Barchester Towers")]);
    state.open_book(BookId(1));
    load(&mut state, BookId(1), detail_of(&first));
    assert_eq!(state.opening_row(), None);

    state.open_book(BookId(2));
    // Also with the detail of book 1 still stored, the screen of book 2 shows book 2.
    state.book.detail = Some(detail_of(&first));
    assert_eq!(
        state.opening_row().map(|r| (r.id, r.title.as_str())),
        Some((BookId(2), "Barchester Towers"))
    );
}

#[test]
fn no_row_anywhere_gives_none() {
    let mut state = listing(vec![row(1, "The Warden")]);
    assert_eq!(state.opening_row(), None);
    state.open_book(BookId(5));
    assert_eq!(state.opening_row(), None);
}
