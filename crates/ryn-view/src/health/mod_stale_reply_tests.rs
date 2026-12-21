//! The reply of the Library health panel of one library does not show after the user
//! switched to another library. Else "Merge" of a duplicate group would merge the books
//! with the same IDs in the other library, and remove one of them.

use super::*;
use ryn_api::health::{DuplicateBook, DuplicateGroup, LibraryHealth, MatchStrength};
use ryn_api::{BookRow, Format, Timestamp};

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec![],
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
        series_group: None,
    }
}

fn health_with(keep: u64, other: u64, title: &str) -> LibraryHealth {
    LibraryHealth {
        duplicates: vec![DuplicateGroup {
            strength: MatchStrength::SameEdition,
            reason: "ISBN 9780141439518".into(),
            books: vec![
                DuplicateBook {
                    row: row(keep, title),
                    size: 1_000,
                },
                DuplicateBook {
                    row: row(other, title),
                    size: 1_000,
                },
            ],
        }],
        duplicate_count: 1,
        ..LibraryHealth::default()
    }
}

#[test]
fn a_health_reply_of_the_library_before_does_not_show() {
    let home = LibraryId("home".into());
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.select_library(home.clone());
    state.go(Screen::Health);

    // The panel of Home (a large library: its first count takes seconds,
    // `docs/library/health.md`, "Speed") starts to load.
    let home_load = state
        .health_load_request()
        .expect("the panel of Home loads");
    assert_eq!(home_load.library, home);

    // Meanwhile the user switches to Work, a small library. Its panel loads and its
    // reply comes first: books 3 and 4 of Work look like the same book.
    state.select_library(work.clone());
    let work_load = state
        .health_load_request()
        .expect("the panel of Work loads");
    assert_eq!(work_load.library, work);
    state.apply_health(&work_load, health_with(3, 4, "Tax Guide 2025"));

    // Then the reply of Home comes: books 12 and 40 of Home.
    state.apply_health(&home_load, health_with(12, 40, "Pride and Prejudice"));

    // The user presses "Merge" on the first group of the panel of Work.
    assert!(state.health.open_duplicate_merge(0));
    let request = state
        .duplicate_merge_request()
        .expect("the merge sheet of the first group is open");
    assert_eq!(request.library, work);
    assert_eq!(
        (request.merge.keep, request.merge.others.clone()),
        (BookId(3), vec![BookId(4)]),
        "the panel of Work shows the duplicate group of Home, and \"Merge\" sends books 12 \
         and 40 of Home to Work: book 40 of Work goes into book 12 of Work and is removed \
         ({:?})",
        request.title
    );
}
