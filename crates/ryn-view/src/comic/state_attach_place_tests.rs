use std::path::PathBuf;

use ryn_api::{BookId, ComicBook, ComicPage, FileId, LibraryId, ReaderSettings, ReadingDirection};

use super::*;
use crate::reader::source::AddTarget;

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

fn place(page: usize) -> ReadingPosition {
    ReadingPosition {
        chapter: format!("Saga 001/page{page:02}.jpg"),
        offset: page as u32,
    }
}

#[test]
fn add_to_that_book_keeps_the_stored_place_of_the_comic() {
    let home = LibraryId("home".into());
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

    assert!(state.start_add());
    let mine = comic(42, Some(place(17)));
    let in_place = state.attach(home, mine, false);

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
