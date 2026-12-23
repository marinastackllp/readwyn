use std::sync::Mutex;

use ryn_api::{BookQuery, PartialBackend, ReadingPosition};

use super::*;
use crate::reader::place::{BookClose, CloseRequest, PositionRequest};
use crate::reader::source::Source;

/// A backend that records the order of its calls.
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

/// The list after a close comes after the writes of the close. Before, the window listed
/// the books while the reader still wrote: the close changed the version of the library
/// between the list and the facets, and the facets of a library of 10,000 books were
/// counted again: "Close reader" at 10,000 books took 95 ms.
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
            spent: None,
            position: Some(position(80)),
        },
    };
    let request = RefreshRequest {
        library,
        query: BookQuery::default(),
        generation: 1,
    };
    let backend = Calls::default();
    refresh_after_close(&backend, &close, &request).unwrap();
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
