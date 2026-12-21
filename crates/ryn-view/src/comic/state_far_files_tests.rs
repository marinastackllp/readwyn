//! The reader forgets the files of the pages far from its spread: the backend keeps only
//! the page files that the reader asked for last.

use std::path::PathBuf;

use ryn_api::{Bookmark, ComicPage, Timestamp};

use super::*;

fn state(pages: usize) -> ComicState {
    let comic = ComicBook {
        book: BookId(7),
        title: "Flip Book".into(),
        pages: (0..pages)
            .map(|i| ComicPage {
                name: format!("p{i}.png"),
                width: 16,
                height: 24,
                spread: false,
            })
            .collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    };
    ComicState::new(
        Source::Library(LibraryId("home".into())),
        comic,
        ReaderSettings::default(),
    )
}

#[test]
fn a_new_spread_forgets_the_files_of_far_pages_but_not_of_bookmarks() {
    let mut state = state(100);
    state.comic.bookmarks.push(Bookmark {
        id: "b".into(),
        position: ReadingPosition {
            chapter: "p0.png".into(),
            offset: 0,
        },
        title: None,
        text: String::new(),
        created: Timestamp(0),
    });
    for index in 0..20 {
        state
            .files
            .insert(index, Ok(PathBuf::from(format!("/{index}.png"))));
    }
    let spread = Spread {
        first: 50,
        last: 50,
    };
    assert_eq!(state.pages_around(spread), 48..=52);
    let mut kept: Vec<usize> = state.files.keys().copied().collect();
    kept.sort();
    assert_eq!(kept, [0], "only the page of the bookmark stays");

    for index in 40..60 {
        state
            .files
            .insert(index, Ok(PathBuf::from(format!("/{index}.png"))));
    }
    state.pages_around(Spread {
        first: 51,
        last: 51,
    });
    let mut kept: Vec<usize> = state.files.keys().copied().collect();
    kept.sort();
    let near: Vec<usize> = std::iter::once(0)
        .chain(51 - AHEAD - KEEP_AROUND..=51 + AHEAD + KEEP_AROUND)
        .collect();
    assert_eq!(kept, near);
}
