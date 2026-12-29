use ryn_api::test_book_rows::book_row;
use ryn_api::{
    ApiResult, BookId, BookRow, LibraryId, PartialBackend, SeriesNext, SeriesPage, SeriesPlace,
    SeriesStep,
};
use ryn_view::series::actions::load_series;
use ryn_view::state::{Screen, ViewState};

const SERIES: &str = "Discworld";

fn library(name: &str) -> LibraryId {
    LibraryId(name.into())
}

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        authors: vec!["Terry Pratchett".into()],
        ..book_row(id, title)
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

    state.open_series_page(SERIES);
    let Some(home_request) = state.series.load_request(state.library.current.clone()) else {
        panic!("the page of the series of home loads");
    };
    let Ok(home_page) = load_series(&backend, &home_request) else {
        panic!("the page of home");
    };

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

    let _shown = state.apply_series_page(&home_request, home_page);
    assert_eq!(state.screen, Screen::Series);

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
