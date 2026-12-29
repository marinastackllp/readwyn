use super::*;
use crate::library::actions::RefreshReply;
use ryn_api::test_book_rows::numbered_row;
use ryn_api::{ReadingStatus, StatusFilter};

fn row(id: u64, status: Option<ReadingStatus>) -> BookRow {
    BookRow {
        status,
        ..numbered_row(id)
    }
}

fn reply(rows: Vec<BookRow>) -> RefreshReply {
    RefreshReply {
        tab_books: None,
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
    state.library.query.filter.status = Some(StatusFilter::Is(ReadingStatus::CurrentlyReading));
    let asked = state.refresh_request().expect("a library is open");
    state.apply_refresh(
        reply(vec![
            row(1, Some(ReadingStatus::CurrentlyReading)),
            row(2, Some(ReadingStatus::CurrentlyReading)),
        ]),
        asked.generation,
    );

    state.open_book(BookId(1));
    assert_eq!(state.screen, Screen::Book);
    let asked = state.refresh_request().expect("a library is open");
    let follow_up = state.apply_refresh(
        reply(vec![row(2, Some(ReadingStatus::CurrentlyReading))]),
        asked.generation,
    );

    assert_eq!(state.screen, Screen::Book);
    assert_eq!(state.book.selected, Some(BookId(1)));
    assert_eq!(follow_up.load_detail, Some(BookId(1)));
}

#[test]
fn a_book_taken_out_of_the_3d_library_survives_a_refresh() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    state.library.query.filter.text = Some("Austen".into());
    let asked = state.refresh_request().expect("a library is open");
    state.apply_refresh(reply(vec![row(1, None)]), asked.generation);

    state.open_book_from_3d(BookId(7));
    assert_eq!(state.screen, Screen::Book);

    let asked = state.refresh_request().expect("a library is open");
    let follow_up = state.apply_refresh(reply(vec![row(1, None)]), asked.generation);

    assert_eq!(state.screen, Screen::Book);
    assert_eq!(state.book.selected, Some(BookId(7)));
    assert_eq!(follow_up.load_detail, Some(BookId(7)));
}
