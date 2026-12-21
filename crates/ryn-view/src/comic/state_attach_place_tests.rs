//! "Add to that book" of a comic file that the user opened from the desktop keeps the
//! stored place of the comic of the library: the page of the file does not overwrite it.
//!
//! The test follows `crates/ryn-ui/src/opened/mod.rs` (`attached`) and
//! `crates/ryn-ui/src/comic/mod.rs` (`ComicView::attach`): the reader takes the comic of the
//! library in place with `ComicState::attach`, then stores the place at once with
//! `ComicState::begin_save_position`.

use std::path::PathBuf;

use ryn_api::{BookId, ComicBook, ComicPage, FileId, LibraryId, ReaderSettings, ReadingDirection};

use super::*;
use crate::reader::source::AddTarget;

/// The 24 pages of the comic. A CBZ and a CB7 of the same scan have the same pages.
fn pages() -> Vec<ComicPage> {
    (0..24)
        .map(|i| ComicPage {
            name: format!("Saga 001/page{i:02}.jpg"),
            width: 1988,
            height: 3056,
            spread: false,
        })
        .collect()
}

fn comic(book: u64, position: Option<ReadingPosition>) -> ComicBook {
    ComicBook {
        book: BookId(book),
        title: "Saga 001".into(),
        pages: pages(),
        direction: ReadingDirection::LeftToRight,
        position,
        series: None,
        bookmarks: Vec::new(),
    }
}

/// The stored place of page `page` (from 0): the name of the page and its index.
fn place(page: usize) -> ReadingPosition {
    ReadingPosition {
        chapter: format!("Saga 001/page{page:02}.jpg"),
        offset: page as u32,
    }
}

#[test]
fn add_to_that_book_keeps_the_stored_place_of_the_comic() {
    let home = LibraryId("home".into());
    // The user opens "Saga 001.cb7" from the desktop. A file outside every library starts
    // at its first page (`docs/reading/reader.md`, "A file outside every library").
    let file = OutsideFile::new(
        FileId(9),
        PathBuf::from("/cache/opened-files/Saga 001.cb7"),
        vec![AddTarget {
            library: home.clone(),
            name: "Home".into(),
            books: 120,
            current: true,
        }],
    );
    let mut state = ComicState::for_file(file, comic(0, None), ReaderSettings::default());
    assert_eq!(state.page, 0);

    // "Add to Home library"; the review says that "Saga 001" looks like a comic that the
    // user has, and the user keeps its first choice "Add to that book". Comic 42 of the
    // library is a CBZ of the same scan, read to page 18 (index 17).
    assert!(state.start_add());
    let mine = comic(42, Some(place(17)));
    let in_place = state.attach(home, mine, false);

    // `ComicView::attach` stores the place at once when the reader took the book in place.
    // Else the window opens the comic anew at its stored place (`docs/reading/reader.md`,
    // "Adding": "Add to that book" ... "the reader opens that book anew at its saved place").
    if in_place {
        let stored = state.begin_save_position().map(|request| request.position);
        assert!(
            stored.is_none() || stored == Some(place(17)),
            "after \"Add to that book\", the reader stores {stored:?} as the place of comic \
             42: the first page of the file overwrites the stored place, page 18 ({:?}), and \
             the progress is lost",
            place(17)
        );
    }
}
