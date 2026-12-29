use ryn_api::CoverOrigin;
use ryn_store::{BlobRef, Event, HealthRow, Store};

use super::cover_origin::{BOOK, library, set};

fn settle(store: &mut Store, cover: &BlobRef) {
    store
        .append(vec![Event::TallerCoverNotFound {
            book: BOOK,
            cover: cover.clone(),
            sources: vec!["openlibrary".into(), "google".into()],
        }])
        .unwrap();
}

fn row(store: &Store) -> HealthRow {
    store
        .cache()
        .health_rows()
        .unwrap()
        .into_iter()
        .find(|r| r.id == BOOK)
        .unwrap()
}

#[test]
fn the_record_settles_the_current_cover_and_a_new_cover_is_not_settled() {
    let (_dir, mut store) = library();
    let first = set(&mut store, b"first", Some(CoverOrigin::BookFile));
    assert!(!row(&store).cover_settled);

    settle(&mut store, &first);
    assert!(row(&store).cover_settled);

    set(
        &mut store,
        b"second",
        Some(CoverOrigin::Fetched("google".into())),
    );
    assert!(!row(&store).cover_settled);
    settle(&mut store, &first);
    assert!(!row(&store).cover_settled);
}

#[test]
fn the_settled_cover_survives_a_rebuild_of_the_cache() {
    let (_dir, mut store) = library();
    let cover = set(&mut store, b"first", None);
    settle(&mut store, &cover);

    store.rebuild_cache().unwrap();

    assert!(row(&store).cover_settled);
}

#[test]
fn a_health_row_says_if_the_user_chose_the_cover() {
    let (_dir, mut store) = library();
    set(&mut store, b"first", None);
    assert!(!row(&store).cover_chosen);
    set(&mut store, b"second", Some(CoverOrigin::Chosen));
    assert!(row(&store).cover_chosen);
    set(&mut store, b"third", Some(CoverOrigin::BookFile));
    assert!(!row(&store).cover_chosen);
}

#[test]
fn the_record_belongs_to_its_book_and_keeps_no_blob() {
    let cover: BlobRef = format!("{}.jpg", "a".repeat(64)).parse().unwrap();
    let event = Event::TallerCoverNotFound {
        book: BOOK,
        cover,
        sources: vec!["openlibrary".into()],
    };
    assert_eq!(event.book(), Some(BOOK));
    assert!(event.blobs().is_empty());
}

#[test]
fn compaction_deletes_the_record_with_a_removed_book() {
    let (dir, mut store) = library();
    let cover = set(&mut store, b"first", None);
    settle(&mut store, &cover);
    store
        .append(vec![Event::BookRemoved { book: BOOK }])
        .unwrap();

    store.compact().unwrap();

    let log = dir.path().join("data/log");
    let text: String = std::fs::read_dir(&log)
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    assert!(text.contains("book_removed"), "{text}");
    assert!(!text.contains("taller_cover_not_found"), "{text}");
}
