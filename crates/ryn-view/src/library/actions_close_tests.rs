use std::sync::Mutex;

use ryn_api::{BookQuery, PartialBackend, ReadingPosition};

use super::*;
use crate::open_stores::OpenStores;
use crate::reader::place::{BookClose, CloseRequest, PositionRequest};
use crate::reader::source::Source;
use crate::store_order::StoreOrder;

#[derive(Default)]
struct Calls(Mutex<Vec<&'static str>>);

impl Calls {
    fn push(&self, call: &'static str) {
        self.0.lock().unwrap().push(call);
    }
}

impl PartialBackend for Calls {
    fn set_reading_position(&self, _: &LibraryId, _: BookId, _: &ReadingPosition) -> ApiResult<()> {
        self.push("set_reading_position");
        Ok(())
    }

    fn close_reader(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.push("close_reader");
        Ok(())
    }

    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        self.push("list_books");
        Ok(Vec::new())
    }

    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        self.push("facets");
        Ok(Facets::default())
    }
}

#[test]
fn the_list_after_a_close_comes_after_the_writes_of_the_close() {
    let library = LibraryId("lib".into());
    let position = |offset| ReadingPosition {
        chapter: "ch1.xhtml".into(),
        offset,
    };
    let close = BookClose {
        note: None,
        save: Some(PositionRequest {
            library: library.clone(),
            book: BookId(7),
            position: position(40),
        }),
        close: CloseRequest {
            source: Source::Library(library.clone()),
            book: BookId(7),
            adding: false,
            spent: None,
            added: None,
            position: Some(position(80)),
        },
        turn: StoreOrder::default().next(),
    };
    let close = close.begin(&OpenStores::default());
    let request = RefreshRequest {
        library,
        query: BookQuery::default(),
        generation: 1,
        counts_tab_books: false,
    };
    let backend = Calls::default();
    let (place, list) = refresh_after_close(&backend, close.store, &request);
    assert!(place.is_ok() && list.is_ok());
    assert_eq!(
        *backend.0.lock().unwrap(),
        vec![
            "set_reading_position",
            "set_reading_position",
            "close_reader",
            "list_books",
            "facets"
        ]
    );
}
