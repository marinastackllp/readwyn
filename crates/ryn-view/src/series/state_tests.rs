use super::*;
use ryn_api::{BookId, BookRow, SeriesPlace};

fn state(name: Option<&str>) -> SeriesState {
    SeriesState {
        name: name.map(str::to_owned),
        ..SeriesState::default()
    }
}

fn library() -> LibraryId {
    LibraryId("main".into())
}

/// The request of the page of `name` that `series` asked for last.
fn asked(series: &mut SeriesState, name: &str) -> SeriesRequest {
    let shown = series.name.replace(name.to_owned());
    let request = series.load_request(Some(library()));
    series.name = shown;
    request.expect("a library and a series")
}

fn page(books: u32) -> SeriesPage {
    SeriesPage {
        books,
        ..SeriesPage::default()
    }
}

#[test]
fn the_load_request_needs_a_library_and_a_series() {
    let library = library();
    assert_eq!(state(Some("Dune")).load_request(None), None);
    assert_eq!(state(None).load_request(Some(library.clone())), None);
    assert_eq!(
        state(Some("Dune")).load_request(Some(library.clone())),
        Some(SeriesRequest {
            library,
            series: "Dune".to_owned(),
            seq: 1,
        })
    );
}

#[test]
fn a_reply_of_an_earlier_load_changes_nothing() {
    let mut series = state(Some("Dune"));
    let before = asked(&mut series, "Dune");
    let after = asked(&mut series, "Dune");
    assert_eq!(
        series.apply_series(&after, page(3)),
        SeriesApplied::Shown { gone: false }
    );
    assert_eq!(series.apply_series(&before, page(5)), SeriesApplied::Stale);
    assert_eq!(series.page, Some(page(3)));
}

#[test]
fn a_reply_for_another_series_changes_nothing() {
    let mut series = state(Some("Dune"));
    let foundation = asked(&mut series, "Foundation");
    assert_eq!(
        series.apply_series(&foundation, page(3)),
        SeriesApplied::Stale
    );
    assert_eq!(series.page, None);

    let mut closed = state(None);
    let dune = asked(&mut closed, "Dune");
    assert_eq!(closed.apply_series(&dune, page(3)), SeriesApplied::Stale);
    assert_eq!(closed.page, None);
}

#[test]
fn a_reply_with_books_shows_and_stays_on_the_page() {
    let mut series = state(Some("Dune"));
    let dune = asked(&mut series, "Dune");
    assert_eq!(
        series.apply_series(&dune, page(3)),
        SeriesApplied::Shown { gone: false }
    );
    assert_eq!(series.page, Some(page(3)));
}

#[test]
fn a_reply_without_books_shows_and_says_that_the_series_went() {
    let mut series = state(Some("Dune"));
    let dune = asked(&mut series, "Dune");
    assert_eq!(
        series.apply_series(&dune, page(0)),
        SeriesApplied::Shown { gone: true }
    );
    assert_eq!(series.page, Some(page(0)));
}

fn row(id: u64, readable: bool) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec![],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: ryn_api::Timestamp(0),
        languages: vec![],
        formats: vec![],
        readable,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

fn place(row: BookRow) -> SeriesPlace {
    SeriesPlace::Book {
        number: row.id.0 as f64,
        row,
        finished: false,
    }
}

fn with_next(book: u64, places: Vec<SeriesPlace>) -> SeriesState {
    SeriesState {
        page: Some(SeriesPage {
            next: Some(ryn_api::SeriesNext {
                step: ryn_api::SeriesStep::Start,
                book: BookId(book),
                title: format!("Book {book}"),
            }),
            places,
            ..page(2)
        }),
        ..state(Some("Dune"))
    }
}

#[test]
fn the_next_book_opens_in_the_reader_only_if_it_is_readable() {
    assert_eq!(state(Some("Dune")).next_request(), None, "no page");
    assert_eq!(
        SeriesState {
            page: Some(page(2)),
            ..state(Some("Dune"))
        }
        .next_request(),
        None,
        "no next book"
    );
    let places = vec![place(row(1, true)), place(row(2, false))];
    assert_eq!(
        with_next(1, places.clone()).next_request(),
        Some(NextBook {
            book: BookId(1),
            readable: true,
        })
    );
    assert_eq!(
        with_next(2, places.clone()).next_request(),
        Some(NextBook {
            book: BookId(2),
            readable: false,
        })
    );
    assert_eq!(
        with_next(3, places).next_request(),
        Some(NextBook {
            book: BookId(3),
            readable: false,
        }),
        "a book that is not on the page"
    );
}

#[test]
fn a_cmd_click_on_a_series_selects_or_clears_all_its_books() {
    let mut series_row = row(1, true);
    series_row.series_group = Some(Box::new(ryn_api::SeriesGroup {
        name: "Dune".into(),
        rows: vec![row(1, true), row(2, true), row(3, true)],
        size: None,
        read: None,
    }));
    let mut view = crate::state::ViewState::default();
    view.selection.toggle(BookId(2));
    view.toggle_series_selection(&series_row);
    assert!(
        [1, 2, 3]
            .iter()
            .all(|id| view.selection.contains(BookId(*id)))
    );
    view.toggle_series_selection(&series_row);
    assert!(view.selection.is_empty());
}

#[test]
fn opening_the_page_of_a_series_clears_the_selection() {
    let mut view = ViewState::default();
    view.selection.toggle(BookId(1));
    view.open_series_page("Dune");
    assert!(view.selection.is_empty());
    assert_eq!(view.screen, Screen::Series);
    assert_eq!(view.series.name.as_deref(), Some("Dune"));
}

#[test]
fn a_series_without_books_leaves_its_page_for_the_library() {
    let mut view = ViewState::default();
    view.library.current = Some(library());
    view.open_series("Dune");
    let dune = asked(&mut view.series, "Dune");
    assert_eq!(
        view.apply_series_page(&dune, page(3)),
        SeriesPageApplied::Shown { go: None }
    );
    assert_eq!(
        view.apply_series_page(&dune, page(0)),
        SeriesPageApplied::Shown {
            go: Some(Screen::Library)
        }
    );
    let foundation = asked(&mut view.series, "Foundation");
    assert_eq!(
        view.apply_series_page(&foundation, page(0)),
        SeriesPageApplied::Stale
    );
    view.screen = Screen::Book;
    let dune = asked(&mut view.series, "Dune");
    assert_eq!(
        view.apply_series_page(&dune, page(0)),
        SeriesPageApplied::Shown { go: None }
    );
    // The page of the series of the same name in another library.
    let mut other = asked(&mut view.series, "Dune");
    other.library = LibraryId("other".into());
    assert_eq!(
        view.apply_series_page(&other, page(3)),
        SeriesPageApplied::Stale
    );
}

#[test]
fn the_next_book_opens_the_reader_only_from_its_book_screen() {
    let mut view = ViewState::default();
    let readable = NextBook {
        book: BookId(1),
        readable: true,
    };
    let unreadable = NextBook {
        readable: false,
        ..readable
    };
    view.screen = Screen::Series;
    assert!(!view.reads_next(readable));
    view.screen = Screen::Book;
    assert!(view.reads_next(readable));
    assert!(!view.reads_next(unreadable));
}
