//! The list from the kept rows equals the list that the store reads, after each kind of
//! change of a book.

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, BookRow, Filter, HighlightColor, LibraryId, NewHighlight, ReadingPosition,
    ReadingStatus, SortKey, StatusFilter,
};
use ryn_library_list::kept_rows::doors;

use crate::Core;

fn core(home: &std::path::Path) -> Core {
    Core::new(
        crate::config::Paths::for_home(home),
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

fn queries() -> Vec<BookQuery> {
    let mut queries: Vec<BookQuery> = SortKey::ALL
        .into_iter()
        .flat_map(|sort| {
            [false, true].map(|descending| BookQuery {
                sort,
                descending,
                ..BookQuery::default()
            })
        })
        .collect();
    queries.push(BookQuery {
        filter: Filter {
            status: Some(StatusFilter::Is(ReadingStatus::Read)),
            ..Filter::default()
        },
        ..BookQuery::default()
    });
    queries
}

/// The list of `query` from the kept rows, and the list that the store reads.
fn both(core: &Core, library: &LibraryId, query: &BookQuery) -> (Vec<BookRow>, Vec<BookRow>) {
    let kept = core.list_books(library, query).unwrap();
    let held = doors::take(&core.library_list_fields.kept_rows);
    let read = core.list_books(library, query).unwrap();
    doors::put_back(&core.library_list_fields.kept_rows, held);
    (kept, read)
}

fn check(core: &Core, library: &LibraryId, after: &str) {
    // A list of all books keeps the rows.
    core.list_books(library, &BookQuery::default()).unwrap();
    assert!(
        doors::are_kept(&core.library_list_fields.kept_rows),
        "{after}: no kept rows"
    );
    for query in queries() {
        let (kept, read) = both(core, library, &query);
        assert_eq!(kept, read, "{after}: {query:?}");
    }
}

#[test]
fn the_kept_rows_follow_each_change_of_a_book() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let core = core(&home);
    ryn_fixtures::calibre::write_standard_library(&home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let books: Vec<BookId> = core
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .iter()
        .map(|row| row.id)
        .collect();
    assert!(books.len() >= 4);
    check(&core, &library, "the import");

    core.set_books_status(&library, &books[..2], Some(ReadingStatus::Read))
        .unwrap();
    check(&core, &library, "a status");
    core.set_rating(&library, books[1], Some(8)).unwrap();
    check(&core, &library, "a rating");
    core.set_books_shelf(&library, &books[1..3], "Favourites", true)
        .unwrap();
    check(&core, &library, "a shelf");
    core.record_progress(&library, books[2], 37.).unwrap();
    check(&core, &library, "a progress");

    let reader = core.open_reader(&library, books[3]).unwrap();
    let chapter = reader.chapters[0].clone();
    core.set_reading_position(
        &library,
        books[3],
        &ReadingPosition {
            chapter,
            offset: 40,
        },
    )
    .unwrap();
    core.create_highlight(
        &library,
        books[3],
        &NewHighlight {
            chapter: 0,
            start: 0,
            end: 12,
            color: HighlightColor::default(),
            note: Some("A note".into()),
        },
    )
    .unwrap();
    core.close_reader(&library, books[3]).unwrap();
    check(&core, &library, "a reading with a highlight");

    core.rename_shelf(&library, "Favourites", "Best").unwrap();
    check(&core, &library, "a renamed shelf");
    core.remove_books(&library, &books[..1]).unwrap();
    check(&core, &library, "a removal");
}
