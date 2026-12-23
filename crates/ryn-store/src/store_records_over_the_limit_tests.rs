//! The reader of the log leaves out a line over `MAX_RECORD_BYTES`. So the store refuses a
//! record of such a line before the log changes: a change that the append took is there
//! after the next open.

use super::*;
use crate::StepClock;
use crate::log::{
    EVENT_FRAME_BYTES, MAX_RECORD_BYTES, encode_line, fits_in_a_record, read_segment,
};

fn open(root: &Path) -> Store {
    Store::open(
        &root.join("data"),
        &root.join("cache/index.db"),
        StepClock::at(1_000_000, 1000),
        "owner-1",
    )
    .unwrap()
}

fn added(book: u64) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: format!("Book {book}"),
        authors: vec!["Somebody".into()],
        added_at: Timestamp(1),
    }
}

fn notes(book: u64, len: usize) -> Event {
    Event::ExtraSet {
        book: BookId(book),
        key: "#notes".into(),
        value: Some("x".repeat(len)),
    }
}

/// The length of the extra field `#notes` of each book, or `None` for a book without it.
fn books(store: &Store) -> Vec<(BookId, Option<usize>)> {
    [1, 2]
        .into_iter()
        .filter_map(|id| {
            let detail = store.cache().book(BookId(id), store.blobs()).unwrap()?;
            Some((BookId(id), detail.extra.get("#notes").map(String::len)))
        })
        .collect()
}

#[test]
fn a_change_that_the_append_took_is_there_after_the_next_open() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    store.append(vec![added(1)]).unwrap();
    let before = fs::read(store.writer.segment_path()).unwrap();
    let mut taken = Vec::new();
    for change in [
        vec![notes(1, MAX_RECORD_BYTES)],
        vec![added(2), notes(2, MAX_RECORD_BYTES)],
    ] {
        taken.push(store.append(change));
    }
    let shown = books(&store);
    drop(store);
    let store = open(dir.path());
    assert_eq!(books(&store), shown, "the next open lost a change");

    assert!(
        taken
            .iter()
            .all(|t| matches!(t, Err(StoreError::Invalid(_)))),
        "the append took a record that the reader leaves out"
    );
    assert_eq!(shown, [(BookId(1), None)]);
    let segments = fs::read_dir(dir.path().join("data/log")).unwrap().count();
    assert_eq!(segments, 1);
    let log = dir.path().join("data/log/000001.jsonl");
    assert_eq!(fs::read(log).unwrap(), before);
}

#[test]
fn the_longest_line_that_the_reader_takes_is_written_and_one_byte_more_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    // The line without its newline.
    let frame = encode_line(1, Timestamp(5), "owner-1", &notes(1, 0)).len() - 1;
    let room = MAX_RECORD_BYTES - frame;
    assert!(writer.append(Timestamp(5), &[notes(1, room + 1)]).is_err());
    assert!(!writer.segment_path().exists());
    writer.append(Timestamp(5), &[notes(1, room)]).unwrap();
    let segment = read_segment(writer.segment_path()).unwrap();
    assert_eq!(segment.records.len(), 1);
    assert_eq!(segment.records[0].event, notes(1, room));
}

#[test]
fn an_event_that_fits_is_never_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut writer = SegmentWriter::open(dir.path(), &"p".repeat(32)).unwrap();
    writer.continue_after(u64::MAX - 10).unwrap();
    let frame = serde_json::to_string(&notes(1, 0)).unwrap().len();
    let room = MAX_RECORD_BYTES - EVENT_FRAME_BYTES - frame;
    assert!(fits_in_a_record(&notes(1, room)));
    assert!(!fits_in_a_record(&notes(1, room + 1)));
    writer
        .append(Timestamp(i64::MIN), &[notes(1, room), added(2)])
        .unwrap();
}
