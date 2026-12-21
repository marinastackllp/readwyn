//! A call on one highlight or one shelf reads one row (`docs/security.md`), also for 5,000
//! highlights of one book or one book on 5,000 shelves. A read of every highlight or every
//! shelf of the book for each call makes the cost of a session grow with the square of its
//! calls.

use tempfile::TempDir;

use super::*;

fn open() -> (TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("cache.db")).unwrap();
    (dir, cache)
}

fn apply(cache: &mut Cache, events: Vec<Event>) {
    let first = cache.applied().unwrap() + 1;
    let records: Vec<LogRecord> = events
        .into_iter()
        .zip(first..)
        .map(|(event, seq)| LogRecord {
            seq,
            ts: Timestamp(1),
            by: "mac".to_owned(),
            event,
        })
        .collect();
    cache.apply(&records, &[]).unwrap();
}

fn added() -> Event {
    Event::BookAdded {
        book: BookId(1),
        title: "Zoo Book".to_owned(),
        authors: vec!["Zoo Author".to_owned()],
        added_at: Timestamp(1),
    }
}

fn highlight(id: &str, progress: f32) -> Event {
    Event::AnnotationSet {
        book: BookId(1),
        id: id.into(),
        kind: AnnotationKind::Highlight,
        text: format!("The text of {id}"),
        note: None,
        chapter_title: Some("Chapter 2".into()),
        chapter_index: Some(1),
        chapter_progress: progress,
        position: String::new(),
        created: Some(Timestamp(1)),
        modified: Some(Timestamp(1)),
        source: "mac".into(),
        color: HighlightColor::Yellow,
        context: None,
        anchor: None,
        location: None,
    }
}

#[test]
fn one_annotation_is_the_annotation_of_the_detail() {
    let (dir, mut cache) = open();
    apply(
        &mut cache,
        vec![
            added(),
            highlight("h1", 0.1),
            highlight("h2", 0.2),
            highlight("h3", 0.3),
        ],
    );
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let detail = cache.book(BookId(1), &blobs).unwrap().unwrap();
    assert_eq!(detail.annotations.len(), 3);
    for expected in &detail.annotations {
        let one = cache.annotation(BookId(1), &expected.id).unwrap();
        assert_eq!(one.as_ref(), Some(expected));
    }
    assert_eq!(cache.annotation(BookId(1), "h4").unwrap(), None);
    assert_eq!(cache.annotation(BookId(2), "h1").unwrap(), None);
}

#[test]
fn a_detail_without_notes_keeps_the_rest_of_the_book() {
    let (dir, mut cache) = open();
    apply(&mut cache, vec![added(), highlight("h1", 0.1)]);
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let full = cache.book(BookId(1), &blobs).unwrap().unwrap();
    let lean = cache
        .book_without_notes(BookId(1), &blobs)
        .unwrap()
        .unwrap();
    assert!(lean.annotations.is_empty());
    assert!(lean.bookmarks.is_empty());
    assert_eq!(full.annotations.len(), 1);
    assert_eq!(lean.row, full.row);
    assert_eq!(lean.files, full.files);
    assert_eq!(lean.page_count, full.page_count);
    assert!(
        cache
            .book_without_notes(BookId(2), &blobs)
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_shelf_of_a_book_is_one_row() {
    let (_dir, mut cache) = open();
    assert_eq!(cache.book_on_shelf(BookId(1), "Shelf 1").unwrap(), None);
    apply(&mut cache, vec![added()]);
    assert_eq!(
        cache.book_on_shelf(BookId(1), "Shelf 1").unwrap(),
        Some(false)
    );
    let shelves: Vec<Event> = (0..100)
        .map(|i| Event::ShelfAdded {
            book: BookId(1),
            shelf: format!("Shelf {i}"),
        })
        .collect();
    apply(&mut cache, shelves);
    assert_eq!(
        cache.book_on_shelf(BookId(1), "Shelf 1").unwrap(),
        Some(true)
    );
    assert_eq!(
        cache.book_on_shelf(BookId(1), "Shelf 99").unwrap(),
        Some(true)
    );
    assert_eq!(
        cache.book_on_shelf(BookId(1), "Shelf 100").unwrap(),
        Some(false)
    );
    assert_eq!(
        cache.book_on_shelf(BookId(1), "shelf 1").unwrap(),
        Some(false)
    );
    assert_eq!(cache.book_on_shelf(BookId(2), "Shelf 1").unwrap(), None);
}
