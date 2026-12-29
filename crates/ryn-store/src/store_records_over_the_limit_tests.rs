use super::*;
use crate::log::{
    EVENT_FRAME_BYTES, MAX_RECORD_BYTES, encode_line, fits_in_a_record, read_segment,
};
use crate::test_library::{added, dirs, open};

fn notes(book: u64, len: usize) -> Event {
    Event::ExtraSet {
        book: BookId(book),
        key: "#notes".into(),
        value: Some("x".repeat(len)),
    }
}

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
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1, "Book")]).unwrap();
    let before = fs::read(store.writer.segment_path()).unwrap();
    let mut taken = Vec::new();
    for change in [
        vec![notes(1, MAX_RECORD_BYTES)],
        vec![added(2, "Book"), notes(2, MAX_RECORD_BYTES)],
    ] {
        taken.push(store.append(change));
    }
    let shown = books(&store);
    drop(store);
    let store = open(&d);
    assert_eq!(books(&store), shown, "the next open lost a change");

    assert!(
        taken
            .iter()
            .all(|t| matches!(t, Err(StoreError::Invalid(_)))),
        "the append took a record that the reader leaves out"
    );
    assert_eq!(shown, [(BookId(1), None)]);
    let segments = fs::read_dir(d.data.join("log")).unwrap().count();
    assert_eq!(segments, 1);
    let log = d.data.join("log/000001.jsonl");
    assert_eq!(fs::read(log).unwrap(), before);
}

#[test]
fn the_longest_line_that_the_reader_takes_is_written_and_one_byte_more_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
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
        .append(Timestamp(i64::MIN), &[notes(1, room), added(2, "Book")])
        .unwrap();
}
