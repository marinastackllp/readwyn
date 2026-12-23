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
        reviewed: false,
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

    let home_load = state
        .health_load_request()
        .expect("the panel of Home loads");
    assert_eq!(home_load.library, home);

    state.select_library(work.clone());
    let work_load = state
        .health_load_request()
        .expect("the panel of Work loads");
    assert_eq!(work_load.library, work);
    state.apply_health(&work_load, health_with(3, 4, "Tax Guide 2025"));

    state.apply_health(&home_load, health_with(12, 40, "Pride and Prejudice"));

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
