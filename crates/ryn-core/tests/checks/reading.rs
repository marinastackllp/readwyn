#[path = "../support/mod.rs"]
mod support;

use std::fs;

use ryn_api::calls::*;
use ryn_api::{BookId, BookKind, BookQuery, Filter, ReadOutcome, ReadingStatus, StatusFilter};
use support::{Env, record_count};

const PIRANESI: BookId = BookId(7);

#[test]
fn a_book_has_one_status_and_a_history_of_reads() {
    let env = Env::new();
    let lib = env.imported();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let book = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(book.row.status, Some(ReadingStatus::CurrentlyReading));
    assert_eq!(book.reads.len(), 1);
    assert_eq!(book.reads[0].outcome, ReadOutcome::InProgress);
    let started = book.reads[0].started.unwrap();

    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    let book = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(book.reads[0].outcome, ReadOutcome::Finished);
    assert_eq!(book.reads[0].started, Some(started));
    assert!(book.reads[0].finished.unwrap() > started);
    assert_eq!(book.row.percent_read, Some(100.0));

    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let book = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(book.reads.len(), 2);
    assert_eq!(book.reads[1].outcome, ReadOutcome::InProgress);

    let reading = env
        .core
        .list_books(
            &lib,
            &BookQuery {
                filter: Filter {
                    status: Some(StatusFilter::Is(ReadingStatus::CurrentlyReading)),
                    ..Filter::default()
                },
                ..BookQuery::default()
            },
        )
        .unwrap();
    assert!(reading.iter().any(|b| b.id == PIRANESI));
}

#[test]
fn shelves_rating_and_review() {
    let env = Env::new();
    let lib = env.imported();
    env.core.set_shelf(&lib, PIRANESI, "owned", true).unwrap();
    env.core
        .set_shelf(&lib, PIRANESI, "favorites", false)
        .unwrap();
    assert!(env.core.set_shelf(&lib, PIRANESI, "to-read", true).is_err());
    env.core.set_rating(&lib, PIRANESI, Some(9)).unwrap();
    env.core
        .set_review(&lib, PIRANESI, Some("  Strange and lovely.  ".into()))
        .unwrap();
    let book = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(book.row.shelves, ["owned"]);
    assert_eq!(book.row.rating, Some(9));
    assert_eq!(book.review.as_deref(), Some("Strange and lovely."));
    env.core.set_rating(&lib, PIRANESI, None).unwrap();
    assert_eq!(env.core.book(&lib, PIRANESI).unwrap().row.rating, None);
}

#[test]
fn progress_is_written_only_if_it_changed() {
    let env = Env::new();
    let lib = env.imported();
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let before = record_count(&data);
    env.core.record_progress(&lib, PIRANESI, 12.5).unwrap();
    env.core.record_progress(&lib, PIRANESI, 12.5).unwrap();
    env.core.record_progress(&lib, PIRANESI, 12.5).unwrap();
    assert_eq!(record_count(&data), before + 1);
    env.core.record_progress(&lib, PIRANESI, 13.0).unwrap();
    assert_eq!(record_count(&data), before + 2);
    assert_eq!(
        env.core.book(&lib, PIRANESI).unwrap().row.percent_read,
        Some(13.0)
    );
}

#[test]
fn unchanged_values_write_no_record() {
    let env = Env::new();
    let lib = env.imported();
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let before = record_count(&data);
    env.core
        .set_status(&lib, BookId(1), Some(ReadingStatus::Read))
        .unwrap();
    env.core.set_shelf(&lib, BookId(1), "owned", true).unwrap();
    env.core.set_rating(&lib, BookId(1), Some(20)).unwrap();
    env.core
        .set_review(&lib, BookId(1), Some("A classic.".into()))
        .unwrap();
    assert_eq!(record_count(&data), before);
}

#[test]
fn metadata_changes_never_touch_the_book_file() {
    let env = Env::new();
    let lib = env.imported();
    let original = fs::read(
        env.home()
            .join("Calibre Library/Frank Herbert/Dune (1)/Dune - Frank Herbert.epub"),
    )
    .unwrap();
    env.core
        .set_status(&lib, BookId(1), Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core.set_rating(&lib, BookId(1), Some(4)).unwrap();
    env.core
        .set_review(&lib, BookId(1), Some("Changed".into()))
        .unwrap();
    let file = env.core.book_file(&lib, BookId(1)).unwrap();
    assert_eq!(fs::read(&file).unwrap(), original);
    assert_eq!(file.extension().unwrap(), "epub");
}

#[test]
fn removal_hides_and_compaction_deletes() {
    let env = Env::new();
    let lib = env.imported();
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let file = env.core.book_file(&lib, BookId(3)).unwrap();
    env.core.remove_book(&lib, BookId(3)).unwrap();
    assert!(env.core.book(&lib, BookId(3)).is_err());
    assert_eq!(
        env.core
            .list_books(&lib, &BookQuery::default())
            .unwrap()
            .len(),
        7
    );
    assert!(file.is_file());
    let report = env.core.compact(&lib).unwrap();
    assert_eq!(report.books_purged, 1);
    assert!(!file.is_file());
    for segment in fs::read_dir(data.join("log")).unwrap() {
        let text = fs::read_to_string(segment.unwrap().path()).unwrap();
        assert!(!text.contains("Jane Austen"));
    }
    assert_eq!(
        env.core
            .list_books(&lib, &BookQuery::default())
            .unwrap()
            .len(),
        7
    );
}

#[test]
fn last_read_lists_the_books_in_progress_first() {
    let env = Env::new();
    let lib = env.imported();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core.record_progress(&lib, PIRANESI, 30.0).unwrap();
    env.core.record_progress(&lib, BookId(1), 60.0).unwrap();
    env.core
        .set_status(&lib, BookId(1), Some(ReadingStatus::Read))
        .unwrap();
    let rows = env
        .core
        .list_books(
            &lib,
            &BookQuery {
                sort: ryn_api::SortKey::LastRead,
                descending: true,
                ..BookQuery::default()
            },
        )
        .unwrap();
    let dune = rows.iter().position(|r| r.id == BookId(1)).unwrap();
    let reading: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.status == Some(ReadingStatus::CurrentlyReading))
        .map(|(i, _)| i)
        .collect();
    assert!(reading.iter().any(|&i| rows[i].id == PIRANESI));
    assert_eq!(reading, (0..reading.len()).collect::<Vec<_>>());
    assert!(dune >= reading.len());
}

/// The core can count the facets from a list of all books. The counts must equal the
/// counts of a new core, which reads them from the store, after each change.
#[test]
fn the_facets_follow_each_change_of_the_library() {
    let env = Env::new();
    let lib = env.imported();
    let from_store = || {
        Env::core_with(&env.paths, &env.http, &env.secrets)
            .facets(&lib)
            .unwrap()
    };
    let all = || env.core.list_books(&lib, &BookQuery::default()).unwrap();

    all();
    let facets = env.core.facets(&lib).unwrap();
    assert!(!facets.authors.is_empty() && !facets.languages.is_empty());
    assert_eq!(facets, from_store());

    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(env.core.facets(&lib).unwrap(), from_store());

    env.core
        .set_shelf(&lib, PIRANESI, "Favourites", true)
        .unwrap();
    all();
    let facets = env.core.facets(&lib).unwrap();
    assert!(facets.shelves.iter().any(|s| s.value == "Favourites"));
    assert_eq!(facets, from_store());

    let query = BookQuery {
        filter: Filter {
            status: Some(StatusFilter::Is(ReadingStatus::Read)),
            ..Filter::default()
        },
        ..BookQuery::default()
    };
    env.core.remove_book(&lib, BookId(1)).unwrap();
    env.core.list_books(&lib, &query).unwrap();
    assert_eq!(env.core.facets(&lib).unwrap(), from_store());
    all();
    assert_eq!(env.core.facets(&lib).unwrap(), from_store());

    // A comic and a book without a status: the library list asks for the books first,
    // so the sidebar shows these counts of the rows (every field of `Facets`).
    let Some(comic) = ryn_test_rules::private::file("corpus/comics/the-lantern-keeper-1.cbz")
    else {
        return;
    };
    let report = env.core.add_books(&lib, &[comic]).unwrap();
    assert_eq!(report.failed, []);
    let rows = all();
    assert!(
        rows.iter().any(|r| r.status.is_none()),
        "a book without a status"
    );
    let facets = env.core.facets(&lib).unwrap();
    assert!(
        facets.kinds.contains(&(BookKind::Comic, 1)),
        "{:?}",
        facets.kinds
    );
    assert_eq!(facets, from_store());
}

#[test]
fn the_facets_count_every_book() {
    let env = Env::new();
    let lib = env.imported();
    let all = env.core.list_books(&lib, &BookQuery::default()).unwrap();
    assert_eq!(env.core.facets(&lib).unwrap().total as usize, all.len());
}

#[test]
fn the_status_counts_of_a_query_follow_the_other_filters() {
    let env = Env::new();
    let lib = env.imported();
    let all = env.core.list_books(&lib, &BookQuery::default()).unwrap();
    let shelf = all
        .iter()
        .flat_map(|row| row.shelves.iter())
        .next()
        .expect("a book of the standard library is on a shelf")
        .clone();
    let status = all
        .iter()
        .find(|row| row.shelves.contains(&shelf))
        .and_then(|row| row.status)
        .expect("a book on the shelf has a status");
    let filter = Filter {
        shelves: vec![shelf.clone()],
        status: Some(StatusFilter::Is(status)),
        ..Filter::default()
    };
    let facets = env.core.facets_for(&lib, &filter).unwrap();
    let on_shelf: Vec<_> = all.iter().filter(|r| r.shelves.contains(&shelf)).collect();
    assert_eq!(facets.total as usize, on_shelf.len());
    let mut statuses = std::collections::BTreeMap::new();
    for row in &on_shelf {
        if let Some(status) = row.status {
            *statuses.entry(status).or_insert(0u32) += 1;
        }
    }
    assert_eq!(facets.statuses, statuses.into_iter().collect::<Vec<_>>());
    assert_eq!(
        env.core.facets_for(&lib, &Filter::default()).unwrap(),
        env.core.facets(&lib).unwrap()
    );
}
