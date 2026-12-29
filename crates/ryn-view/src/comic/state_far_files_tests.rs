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
    let near: Vec<usize> = (45..=57).collect();
    assert_eq!(kept[0], 0, "the page of the bookmark");
    assert_eq!(kept[1..], near);
}

fn load(state: &mut ComicState, spread: Spread) -> Vec<usize> {
    let asked: Vec<usize> = state
        .pages_around(spread)
        .filter(|&index| state.begin_load_page(index).is_some())
        .collect();
    for &index in &asked {
        state.apply_page(index, Ok(PathBuf::from(format!("/{index}.png"))));
    }
    asked
}

#[test]
fn each_new_spread_asks_again_once_for_each_of_its_pages() {
    let mut state = state(100);
    let spread = |page| Spread {
        first: page,
        last: page,
    };
    assert_eq!(load(&mut state, spread(20)), [18, 19, 20, 21, 22]);
    assert_eq!(load(&mut state, spread(20)), [], "the same spread");
    assert_eq!(load(&mut state, spread(19)), [17, 18, 19, 20, 21]);

    state.pages_around(spread(50));
    assert_eq!(
        state.begin_load_page(50),
        Some(PageRequest {
            source: Source::Library(LibraryId("home".into())),
            book: BookId(7),
            index: 50,
        })
    );
    assert_eq!(state.begin_load_page(50), None, "the page extracts");
}

#[test]
fn a_page_that_the_backend_cannot_give_again_keeps_its_file() {
    let mut state = state(10);
    let spread = Spread { first: 4, last: 4 };
    load(&mut state, spread);
    state.pages_around(Spread { first: 5, last: 5 });
    assert!(state.begin_load_page(5).is_some());
    state.apply_page(5, Err(ryn_api::ApiError::other("the server is away")));
    assert_eq!(state.files.get(&5), Some(&Ok(PathBuf::from("/5.png"))));
}
