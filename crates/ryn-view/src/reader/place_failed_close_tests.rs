use std::sync::Mutex;

use ryn_api::{ApiError, PartialBackend};

use super::*;
use crate::store_order::StoreOrder;

#[derive(Default)]
struct Shelf {
    refused: Vec<u32>,
    keeps_files_open: bool,
    stored: Mutex<Vec<u32>>,
}

impl PartialBackend for Shelf {
    fn set_reading_position(
        &self,
        _: &LibraryId,
        _: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        if self.refused.contains(&position.offset) {
            return Err(ApiError::other(format!("no {}", position.offset)));
        }
        self.stored.lock().unwrap().push(position.offset);
        Ok(())
    }

    fn close_file(&self, _: FileId) -> ApiResult<()> {
        match self.keeps_files_open {
            true => Err(ApiError::other("the file stays open")),
            false => Ok(()),
        }
    }

    fn close_reader(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        match self.keeps_files_open {
            true => Err(ApiError::other("the book stays open")),
            false => Ok(()),
        }
    }
}

fn close(turned_to: Option<u32>, last: Option<u32>) -> BookClose {
    let library = LibraryId("lib".into());
    let position = |offset| ReadingPosition {
        chapter: "ch1.xhtml".into(),
        offset,
    };
    BookClose {
        note: None,
        save: turned_to.map(|offset| PositionRequest {
            library: library.clone(),
            book: BookId(7),
            position: position(offset),
        }),
        close: CloseRequest {
            source: Source::Library(library),
            book: BookId(7),
            adding: false,
            spent: Some(FileId(4)),
            added: None,
            position: last.map(position),
        },
        turn: StoreOrder::default().next(),
    }
}

fn failure(shelf: &Shelf, close: &BookClose) -> Option<String> {
    finish_close(shelf, close).err().map(|error| error.message)
}

#[test]
fn the_close_gives_the_failure_of_the_last_place() {
    let shelf = Shelf {
        refused: vec![40],
        ..Shelf::default()
    };
    for (turned_to, last) in [(Some(40), None), (None, Some(40)), (Some(20), Some(40))] {
        let failure = failure(&shelf, &close(turned_to, last));
        let said = Some("Your place was not saved. no 40");
        assert_eq!(failure.as_deref(), said, "{turned_to:?}, {last:?}");
    }
    assert_eq!(failure(&shelf, &close(Some(40), Some(80))), None);
}

#[test]
fn a_file_or_a_book_that_does_not_close_loses_no_place() {
    let shelf = Shelf {
        keeps_files_open: true,
        ..Shelf::default()
    };
    assert_eq!(failure(&shelf, &close(Some(40), Some(80))), None);
    assert_eq!(*shelf.stored.lock().unwrap(), [40, 80]);
}
