use std::fs;

use crate::support::{Env, record_count};
use ryn_api::calls::*;
use ryn_api::{BookId, BookKind, BookQuery, Filter, ReadOutcome, ReadingStatus, StatusFilter};

const PIRANESI: BookId = BookId(7);

#[test]
fn a_book_has_one_status_and_a_history_of_reads() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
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
    let lib = env.imported_books(&[PIRANESI]);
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
fn a_rating_of_a_book_without_a_status_marks_the_book_as_read_without_a_date() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    env.core.set_status(&lib, PIRANESI, None).unwrap();
    let reads_before = env.core.book(&lib, PIRANESI).unwrap().reads.len();
    env.core.set_rating(&lib, PIRANESI, None).unwrap();
    assert_eq!(env.core.book(&lib, PIRANESI).unwrap().row.status, None);
    env.core.set_rating(&lib, PIRANESI, Some(9)).unwrap();
    let book = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(book.row.status, Some(ReadingStatus::Read));
    assert_eq!(book.row.rating, Some(9));
    assert_eq!(book.reads.len(), reads_before + 1);
    let read = book.reads.iter().max_by_key(|r| r.number).unwrap();
    assert_eq!(read.outcome, ReadOutcome::Finished);
    assert_eq!((read.finished, read.rating), (None, Some(9)));

    env.core.set_rating(&lib, PIRANESI, None).unwrap();
    let book = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(book.row.status, Some(ReadingStatus::Read));
    assert_eq!(book.row.rating, None);
}

#[test]
fn a_rating_of_a_book_with_a_status_keeps_the_status() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    for status in [
        ReadingStatus::ToRead,
        ReadingStatus::NextUp,
        ReadingStatus::CurrentlyReading,
        ReadingStatus::DidNotFinish,
    ] {
        env.core.set_status(&lib, PIRANESI, Some(status)).unwrap();
        env.core.set_rating(&lib, PIRANESI, Some(9)).unwrap();
        env.core.set_rating(&lib, PIRANESI, None).unwrap();
        let row = env.core.book(&lib, PIRANESI).unwrap().row;
        assert_eq!(row.status, Some(status));
    }
}

#[test]
fn a_rating_after_no_status_goes_to_the_finished_read_and_adds_no_read() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    let finished = env.core.book(&lib, PIRANESI).unwrap().reads;
    env.core.set_status(&lib, PIRANESI, None).unwrap();
    env.core.set_rating(&lib, PIRANESI, Some(9)).unwrap();
    let book = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(book.row.status, Some(ReadingStatus::Read));
    assert_eq!(book.reads.len(), finished.len());
    let last = |reads: &[ryn_api::ReadRecord]| reads.iter().max_by_key(|r| r.number).cloned();
    let (before, after) = (last(&finished).unwrap(), last(&book.reads).unwrap());
    assert_eq!(after.finished, before.finished);
    assert_eq!(after.rating, Some(9));
}

#[test]
fn progress_is_written_only_if_it_changed() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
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
    let lib = env.imported_books(&[BookId(1)]);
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
    let lib = env.imported_books(&[BookId(1)]);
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
    let lib = env.imported_books(&[BookId(1), BookId(3)]);
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let file = env.core.book_file(&lib, BookId(3)).unwrap();
    env.core.remove_book(&lib, BookId(3)).unwrap();
    assert!(env.core.book(&lib, BookId(3)).is_err());
    assert_eq!(
        env.core
            .list_books(&lib, &BookQuery::default())
            .unwrap()
            .len(),
        1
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
        1
    );
}

#[test]
fn last_read_lists_the_books_in_progress_first() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1), BookId(2), PIRANESI]);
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
    let books: Vec<_> = rows.iter().map(|r| r.id).collect();
    assert_eq!(
        books,
        [PIRANESI, BookId(2), BookId(1)],
        "Dune was read last, but it is not in progress"
    );
}

#[test]
fn the_facets_follow_each_change_of_the_library() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1), BookId(2), PIRANESI]);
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
fn the_status_counts_of_a_query_follow_the_other_filters() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1), BookId(3), PIRANESI]);
    let on_favorites = Filter {
        shelves: vec!["favorites".to_owned()],
        status: Some(StatusFilter::Is(ReadingStatus::Read)),
        ..Filter::default()
    };
    let facets = env.core.facets_for(&lib, &on_favorites).unwrap();
    assert_eq!(facets.total, 2, "Dune and Piranesi");
    let mut statuses = facets.statuses;
    statuses.sort();
    let mut expected = [(ReadingStatus::Read, 1), (ReadingStatus::NextUp, 1)];
    expected.sort();
    assert_eq!(statuses, expected);
    let all = env.core.facets(&lib).unwrap();
    assert_eq!(all.total, 3);
    assert_eq!(env.core.facets_for(&lib, &Filter::default()).unwrap(), all);
}

#[test]
fn a_changed_review_replaces_only_one_that_its_user_saw() {
    use ryn_api::{ReviewAnswer, ReviewChange};
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let review = || env.core.book(&lib, PIRANESI).unwrap().review;
    let set = |text: Option<&str>| {
        let text = text.map(str::to_owned);
        env.core.set_review(&lib, PIRANESI, text).unwrap();
    };
    let change = |text: Option<&str>, replaces: &[Option<&str>]| {
        let replaces = replaces.iter().map(|text| text.map(str::to_owned));
        let change = ReviewChange {
            review: text.map(str::to_owned),
            replaces: replaces.collect(),
        };
        env.core.change_review(&lib, PIRANESI, &change).unwrap()
    };
    let other = |text: Option<&str>| ReviewAnswer::Other(text.map(str::to_owned));

    set(Some("New."));
    for text in [Some("Typed."), Some("  "), None] {
        assert_eq!(change(text, &[None, Some("Old.")]), other(Some("New.")));
        assert_eq!(review().as_deref(), Some("New."), "{text:?}");
    }
    let seen = [Some("Old."), Some(" New.\n")];
    assert_eq!(change(Some(" Typed. "), &seen), ReviewAnswer::Stored);
    assert_eq!(review().as_deref(), Some("Typed."));
    // Only the reply of the first save was lost.
    assert_eq!(change(Some("Typed."), &seen), ReviewAnswer::Stored);
    assert_eq!(change(None, &[Some("Typed.")]), ReviewAnswer::Stored);
    assert_eq!(review(), None);
    // The other computer removed the review that the user saw.
    assert_eq!(change(Some("Mine."), &[Some("Typed.")]), other(None));
    assert_eq!(change(Some("Mine."), &[Some("")]), ReviewAnswer::Stored);
    let long = Some("r".repeat(ryn_api::MAX_REVIEW + 1));
    let change = ReviewChange {
        review: long,
        replaces: vec![Some("Mine.".into())],
    };
    assert!(env.core.change_review(&lib, PIRANESI, &change).is_err());
    assert_eq!(review().as_deref(), Some("Mine."));
}
