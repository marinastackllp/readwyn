//! The page of a series of one library never shows the page of the series with the same name
//! of another library: a late reply of the library before a switch changes nothing. Else the
//! button of the page ("Continue: Mort") opens a book of the other library's numbers.
//!
//! The test drives the calls of the desktop adapters `LibraryWindow::load_series`
//! (`crates/ryn-ui/src/series/page.rs`) and `LibraryWindow::select_library` in a fixed
//! order, with a fake backend. The adapter runs each load on a thread of the background
//! executor, so the reply of a large library can come after the reply of a later load of a
//! small library.

use ryn_api::{
    ApiResult, BookId, BookRow, Format, LibraryId, PartialBackend, SeriesNext, SeriesPage,
    SeriesPlace, SeriesStep, Timestamp,
};
use ryn_view::series::actions::load_series;
use ryn_view::state::{Screen, ViewState};

const SERIES: &str = "Discworld";

fn library(name: &str) -> LibraryId {
    LibraryId(name.into())
}

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec!["Terry Pratchett".into()],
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

fn page(next: u64, title: &str) -> SeriesPage {
    SeriesPage {
        name: SERIES.into(),
        authors: vec!["Terry Pratchett".into()],
        books: 1,
        size: None,
        read: Some(0),
        next: Some(SeriesNext {
            step: SeriesStep::Continue,
            book: BookId(next),
            title: title.into(),
        }),
        places: vec![SeriesPlace::Book {
            number: 4.0,
            row: row(next, title),
            finished: false,
        }],
    }
}

/// Two libraries with the series "Discworld". Book IDs belong to one library: "Mort" is book
/// 4 of "home" and book 21 of "family". Book 4 of "family" is "The Gruffalo".
struct TwoLibraries;

impl PartialBackend for TwoLibraries {
    fn series_page(&self, library: &LibraryId, series: &str) -> ApiResult<SeriesPage> {
        assert_eq!(series, SERIES);
        Ok(match library.0.as_str() {
            "home" => page(4, "Mort"),
            _ => page(21, "Mort"),
        })
    }
}

#[test]
fn a_late_page_of_the_library_before_does_not_show() {
    let backend = TwoLibraries;
    let mut state = ViewState::default();
    let _loads = state.choose_library(library("home"));

    // In "home", the user clicks the series "Discworld": its page loads.
    state.open_series_page(SERIES);
    let Some(home_request) = state.series.load_request(state.library.current.clone()) else {
        panic!("the page of the series of home loads");
    };
    let Ok(home_page) = load_series(&backend, &home_request) else {
        panic!("the page of home");
    };

    // Meanwhile the user presses ⌘2 ("family"), and opens "Discworld" there. That page
    // comes first.
    let _loads = state.choose_library(library("family"));
    state.open_series_page(SERIES);
    let Some(family_request) = state.series.load_request(state.library.current.clone()) else {
        panic!("the page of the series of family loads");
    };
    assert_eq!(family_request.library, library("family"));
    let Ok(family_page) = load_series(&backend, &family_request) else {
        panic!("the page of family");
    };
    let _shown = state.apply_series_page(&family_request, family_page);

    // Then the slow page of "home" comes.
    let _shown = state.apply_series_page(&home_request, home_page);
    assert_eq!(state.screen, Screen::Series);

    // The user presses "Continue: Mort".
    let Some(next) = state.series.next_request() else {
        panic!("the page has a button");
    };
    assert_eq!(
        next.book,
        BookId(21),
        "the page of \"Discworld\" in \"family\" shows the page of \"home\": the late \
         reply of the library before the switch replaced it. \"Continue: Mort\" opens book 4 of \
         \"family\", another book (\"The Gruffalo\")"
    );
}
