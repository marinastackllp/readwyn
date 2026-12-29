use std::path::PathBuf;

use ryn_api::{
    BookDetail, BookId, BookRow, Day, Facets, FinishedBook, LibraryId, ReadingStats, SeriesGroup,
    SeriesPage, SeriesPlace, StatsRange,
};

use crate::book::tests::middlemarch;
use crate::state::ViewState;
use crate::stats::tests::stats;

fn library() -> LibraryId {
    LibraryId("a".into())
}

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

fn detail_of(row: &BookRow) -> BookDetail {
    let mut detail = middlemarch();
    detail.row = row.clone();
    detail
}

fn listing(rows: Vec<BookRow>) -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.set_rows(rows, Facets::default());
    state
}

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

fn list_with_a_series_group(state: &mut ViewState) {
    let mut head = row(1, "The Warden");
    head.series_group = Some(Box::new(SeriesGroup {
        name: "Barsetshire".into(),
        rows: vec![row(1, "The Warden"), row(9, "Doctor Thorne")],
        size: None,
        read: None,
    }));
    state.set_rows(vec![head], Facets::default());
}

fn page_of_a_series(state: &mut ViewState) {
    let place = |number, row| SeriesPlace::Book {
        number,
        row,
        finished: false,
    };
    state.series.page = Some(SeriesPage {
        name: "Barsetshire".into(),
        places: vec![
            place(1.0, row(1, "The Warden")),
            SeriesPlace::Missing { from: 2, to: 2 },
            place(3.0, row(9, "Doctor Thorne")),
        ],
        ..SeriesPage::default()
    });
}

fn books_of_the_notebook(state: &mut ViewState) {
    state.notebook.books = vec![row(1, "The Warden"), row(9, "Doctor Thorne")];
}

fn finished_books_of_the_stats(state: &mut ViewState) {
    let day = Day::new(2026, 10, 4);
    let finished = |library: &str, title| FinishedBook {
        library: LibraryId(library.into()),
        row: row(9, title),
        finished: day,
        rating: None,
        pages: None,
    };
    state.stats.stats = Some(ReadingStats {
        finished: vec![finished("b", "Emma"), finished("a", "Doctor Thorne")],
        ..stats(StatsRange::Month, day, day)
    });
}

#[test]
fn the_row_of_an_opening_book_comes_from_the_list_that_shows_it() {
    type Place = (&'static str, fn(&mut ViewState), fn(&mut ViewState, BookId));
    let places: [Place; 4] = [
        (
            "series group",
            list_with_a_series_group,
            ViewState::open_book,
        ),
        (
            "series page",
            page_of_a_series,
            ViewState::open_book_from_series,
        ),
        ("Notebook", books_of_the_notebook, ViewState::open_book),
        ("stats", finished_books_of_the_stats, ViewState::open_book),
    ];
    for (place, show, open) in places {
        let mut state = listing(vec![row(1, "The Warden")]);
        show(&mut state);
        open(&mut state, BookId(9));
        let opening = state.opening_row().map(|row| (&row.title, &row.cover_path));
        assert_eq!(
            opening,
            Some((
                &"Doctor Thorne".to_owned(),
                &Some(PathBuf::from("/covers/9.jpg"))
            )),
            "{place}"
        );
    }
}

#[test]
fn the_detail_of_the_book_before_does_not_hide_the_row_of_the_next_book() {
    let first = row(1, "The Warden");
    let mut state = listing(vec![first.clone(), row(2, "Barchester Towers")]);
    state.open_book(BookId(1));
    load(&mut state, BookId(1), detail_of(&first));
    assert_eq!(state.opening_row(), None);

    let late = state.detail_request(BookId(1)).expect("a library is open");
    state.open_book(BookId(2));
    state.apply_book_detail(&late, Some(detail_of(&first)));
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
