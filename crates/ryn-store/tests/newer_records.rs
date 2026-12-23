use std::fs;
use std::path::Path;

use ryn_api::{BookId, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Event, Store, log};

fn open(data: &Path, cache: &Path) -> Store {
    Store::open(data, cache, StepClock::at(1_700_000_000_000, 0), "owner-1").unwrap()
}

fn added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec!["Jane Austen".into()],
        added_at: Timestamp(1),
    }
}

fn newer_line(seq: u64, book: u64) -> String {
    let rec = format!(
        r#"{{"seq":{seq},"ts":1700000000000,"v":2,"by":"owner-1","event":{{"type":"title_set","book":{book},"title":"Set in the newer app"}}}}"#
    );
    format!(
        "{{\"rec\":{rec},\"sum\":\"{:08x}\"}}\n",
        crc32fast::hash(rec.as_bytes())
    )
}

#[test]
fn a_change_never_takes_the_number_of_a_newer_record() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("library");
    let cache = dir.path().join("cache").join("index.db");

    {
        let mut store = open(&data, &cache);
        store
            .append(vec![
                added(1, "Emma"),
                Event::TitleSet {
                    book: BookId(1),
                    title: "Emma".into(),
                },
            ])
            .unwrap();
    }

    let newer = data.join("log").join("000002.jsonl");
    fs::write(
        &newer,
        format!(
            "{}{}",
            log::encode_line(
                3,
                Timestamp(1_700_000_000_000),
                "owner-1",
                &Event::TitleSet {
                    book: BookId(1),
                    title: "Emma (newer)".into(),
                },
            ),
            newer_line(4, 1)
        ),
    )
    .unwrap();

    let mut store = open(&data, &cache);
    let records = store
        .append(vec![Event::TitleSet {
            book: BookId(1),
            title: "Emma, changed in the older app".into(),
        }])
        .unwrap();

    assert!(
        records[0].seq > 4,
        "the new record took sequence number {}, but record 4 of the newer Readwyn is in the \
         log (000002.jsonl): the log now has two records with one number, and the newer \
         Readwyn skips one of the two changes",
        records[0].seq
    );
}

#[test]
fn compact_keeps_a_newer_record_of_a_book_that_stays() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("library");
    let cache = dir.path().join("cache").join("index.db");

    {
        let mut store = open(&data, &cache);
        store
            .append(vec![added(1, "Persuasion"), added(2, "Emma")])
            .unwrap();
    }

    let segment = data.join("log").join("000002.jsonl");
    let newer = newer_line(4, 2);
    fs::write(
        &segment,
        format!(
            "{}{newer}",
            log::encode_line(
                3,
                Timestamp(1_700_000_000_000),
                "owner-1",
                &Event::BookRemoved { book: BookId(1) },
            )
        ),
    )
    .unwrap();

    let mut store = open(&data, &cache);
    let report = store.compact().unwrap();
    assert_eq!(report.books_purged, 1);

    let after = fs::read_to_string(&segment).unwrap();
    assert!(
        after.contains(newer.trim_end()),
        "Compact deleted record 4, a change of the book \"Emma\" that stays, which a newer \
         Readwyn wrote; segment 000002.jsonl is now:\n{after}"
    );
}

fn sealed(rec: &str) -> String {
    format!(
        "{{\"rec\":{rec},\"sum\":\"{:08x}\"}}\n",
        crc32fast::hash(rec.as_bytes())
    )
}

fn title(store: &Store, book: u64) -> String {
    store
        .cache()
        .book(BookId(book), store.blobs())
        .unwrap()
        .unwrap()
        .row
        .title
}

#[test]
fn a_record_of_an_unknown_type_in_the_middle_of_a_segment_opens_and_survives_compaction() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("library");
    let cache = dir.path().join("cache").join("index.db");

    {
        let mut store = open(&data, &cache);
        store
            .append(vec![added(1, "Persuasion"), added(2, "Emma")])
            .unwrap();
    }

    let segment = data.join("log").join("000002.jsonl");
    let unknown = sealed(
        r#"{"seq":3,"ts":1700000000000,"v":1,"by":"owner-1","event":{"type":"mood_set","book":2,"mood":"calm"}}"#,
    );
    let ts = Timestamp(1_700_000_000_000);
    fs::write(
        &segment,
        format!(
            "{unknown}{}{}",
            log::encode_line(4, ts, "owner-1", &Event::BookRemoved { book: BookId(1) }),
            log::encode_line(
                5,
                ts,
                "owner-1",
                &Event::TitleSet {
                    book: BookId(2),
                    title: "Emma, again".into(),
                },
            ),
        ),
    )
    .unwrap();

    let mut store = open(&data, &cache);
    assert_eq!(title(&store, 2), "Emma, again");
    let report = store.compact().unwrap();
    assert_eq!(report.books_purged, 1);
    assert_eq!(report.segments_rewritten, 2);

    let after = fs::read_to_string(&segment).unwrap();
    assert!(
        after.starts_with(&unknown),
        "compaction did not keep record 3 byte for byte; 000002.jsonl is now:\n{after}"
    );
    let records = store
        .append(vec![Event::TitleSet {
            book: BookId(2),
            title: "Emma, last".into(),
        }])
        .unwrap();
    assert_eq!(records[0].seq, 6);
    drop(store);
    let store = open(&data, &cache);
    assert_eq!(title(&store, 2), "Emma, last");
}

#[test]
fn compaction_keeps_the_fields_that_a_newer_build_added() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("library");
    let cache = dir.path().join("cache").join("index.db");
    {
        let mut store = open(&data, &cache);
        store
            .append(vec![added(1, "Persuasion"), added(2, "Emma")])
            .unwrap();
    }
    let segment = data.join("log").join("000002.jsonl");
    let newer = sealed(
        r#"{"seq":3,"ts":1700000000000,"v":1,"by":"owner-1","event":{"type":"title_set","book":2,"title":"Emma","subtitle":"A Novel"},"device":"mac-2"}"#,
    );
    fs::write(
        &segment,
        format!(
            "{newer}{}",
            log::encode_line(
                4,
                Timestamp(1_700_000_000_000),
                "owner-1",
                &Event::BookRemoved { book: BookId(1) },
            ),
        ),
    )
    .unwrap();
    let mut store = open(&data, &cache);
    assert_eq!(store.compact().unwrap().segments_rewritten, 2);
    let after = fs::read_to_string(&segment).unwrap();
    assert!(
        after.starts_with(&newer),
        "compaction dropped the fields of a newer build; 000002.jsonl is now:\n{after}"
    );
}

#[test]
fn compaction_keeps_the_rest_of_an_append_whose_records_it_deletes() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("library");
    let cache = dir.path().join("cache").join("index.db");
    {
        let mut store = open(&data, &cache);
        store
            .append(vec![
                added(1, "Persuasion"),
                added(2, "Emma"),
                added(3, "Sanditon"),
            ])
            .unwrap();
        store
            .append(vec![
                Event::TitleSet {
                    book: BookId(2),
                    title: "Emma (2)".into(),
                },
                Event::TitleSet {
                    book: BookId(1),
                    title: "Persuasion (2)".into(),
                },
                Event::TitleSet {
                    book: BookId(3),
                    title: "Sanditon (2)".into(),
                },
                Event::TitleSet {
                    book: BookId(1),
                    title: "Persuasion (3)".into(),
                },
            ])
            .unwrap();
        store
            .append(vec![Event::BookRemoved { book: BookId(1) }])
            .unwrap();
        assert_eq!(store.compact().unwrap().books_purged, 1);
    }
    let store = open(&data, &cache);
    assert_eq!(title(&store, 2), "Emma (2)");
    assert_eq!(title(&store, 3), "Sanditon (2)");
    let segments = log::read_all(&data.join("log")).unwrap();
    assert!(segments.iter().all(|s| !s.discarded_partial));
    let seqs: Vec<u64> = log::into_order(segments).iter().map(|r| r.seq).collect();
    assert!(seqs.contains(&4) && seqs.contains(&6), "{seqs:?}");
}

#[test]
fn compaction_keeps_a_newer_record_of_an_append_whose_last_record_it_deletes() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("library");
    let cache = dir.path().join("cache").join("index.db");
    {
        let mut store = open(&data, &cache);
        store
            .append(vec![added(1, "Persuasion"), added(2, "Emma")])
            .unwrap();
    }
    let segment = data.join("log").join("000002.jsonl");
    let event = r#"{"type":"mood_set","book":2,"mood":"calm"}"#;
    let ts = Timestamp(1_700_000_000_000);
    fs::write(
        &segment,
        format!(
            "{}{}{}",
            sealed(&format!(
                r#"{{"seq":3,"ts":1700000000000,"v":1,"by":"owner-1","event":{event},"more":1,"device":"mac-2"}}"#
            )),
            sealed(&format!(
                r#"{{"seq":4,"ts":1700000000000,"v":1,"by":"owner-1","event":{}}}"#,
                serde_json::to_string(&Event::TitleSet {
                    book: BookId(1),
                    title: "Persuasion (2)".into(),
                })
                .unwrap()
            )),
            log::encode_line(5, ts, "owner-1", &Event::BookRemoved { book: BookId(1) }),
        ),
    )
    .unwrap();
    let mut store = open(&data, &cache);
    store.compact().unwrap();
    let after = fs::read_to_string(&segment).unwrap();
    let kept = sealed(&format!(
        r#"{{"seq":3,"ts":1700000000000,"v":1,"by":"owner-1","event":{event},"device":"mac-2"}}"#
    ));
    assert!(
        after.starts_with(&kept),
        "compaction did not keep record 3 whole; 000002.jsonl is now:\n{after}"
    );
    let read = log::read_segment(&segment).unwrap();
    assert_eq!(read.unread.len(), 1);
    assert!(!read.discarded_partial);
}
