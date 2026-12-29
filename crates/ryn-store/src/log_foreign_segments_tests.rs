use super::*;
use crate::test_library::sealed;
use ryn_api::BookId;

fn title(book: u64, title: &str) -> Event {
    Event::TitleSet {
        book: BookId(book),
        title: title.to_owned(),
    }
}

fn line(seq: u64, event: &Event) -> String {
    encode_line(seq, Timestamp(1), "other-mac", event)
}

fn seqs(segment: &Segment) -> Vec<u64> {
    segment.records.iter().map(|r| r.seq).collect()
}

#[test]
fn a_byte_order_mark_at_the_start_of_a_segment_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000900.jsonl");
    let first = line(1, &title(1, "A"));
    let second = line(2, &title(1, "B"));
    let text = format!("\u{feff}{first}{second}");
    fs::write(&path, text).unwrap();
    let segment = read_segment(&path).unwrap();
    assert_eq!(seqs(&segment), [1, 2]);
    assert!(!segment.discarded_partial);
    assert_eq!(segment.offsets, [0, 3 + first.len() as u64]);
    let writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(writer.last_seq(), 2);
}

#[test]
fn a_byte_order_mark_before_the_only_record_does_not_hide_its_number() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    let only = line(7, &title(1, "A"));
    fs::write(&path, format!("\u{feff}{only}")).unwrap();
    let writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(writer.last_seq(), 7);
}

#[test]
fn a_line_longer_than_the_limit_is_left_out_and_the_others_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    let long = title(1, &"x".repeat(MAX_RECORD_BYTES));
    let text = [
        line(1, &title(1, "A")),
        line(2, &long),
        line(3, &title(1, "C")),
    ]
    .concat();
    fs::write(&path, &text).unwrap();
    let segment = read_segment(&path).unwrap();
    assert_eq!(seqs(&segment), [1, 3]);
    assert!(!segment.discarded_partial);
    assert_eq!(segment.len, text.len() as u64);
    let last = segment.offsets[1];
    assert_eq!(last, (text.len() - line(3, &title(1, "C")).len()) as u64);
}

#[test]
fn a_last_line_longer_than_the_limit_does_not_count_as_the_last_record() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    let long = title(1, &"x".repeat(MAX_RECORD_BYTES));
    let text = [line(4, &title(1, "A")), line(5, &long)].concat();
    fs::write(&path, text).unwrap();
    let writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(writer.last_seq(), 4);
    assert_eq!(seqs(&read_segment(&path).unwrap()), [4]);
}

#[test]
fn a_record_repeated_many_times_is_kept_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    let progress = Event::ProgressRecorded {
        book: BookId(1),
        percent: 42.0,
        at: Timestamp(1),
        source: None,
        undated: false,
    };
    let mut text = line(1, &title(1, "A"));
    text.push_str(&line(2, &progress).repeat(1_000));
    text.push_str(&line(3, &title(1, "B")));
    fs::write(&path, &text).unwrap();
    let segment = read_segment(&path).unwrap();
    assert_eq!(seqs(&segment), [1, 2, 3]);
    assert_eq!(segment.records[1].event, progress);
    assert_eq!(segment.len, text.len() as u64);
}

#[test]
fn a_later_record_of_a_number_in_the_same_segment_is_left_out() {
    let first = line(1, &title(1, "First"));
    let unknown = sealed(
        r#"{"seq":1,"ts":2,"v":1,"by":"other-mac","event":{"type":"mood_set","mood":"calm"}}"#,
    );
    let two = line(2, &title(2, "Two"));
    let second = line(1, &title(1, "Second"));
    for (case, lines, read, unread) in [
        ("another record", [&first, &two, &second], 2, 0),
        ("an unknown type, at once", [&unknown, &unknown, &two], 1, 1),
        ("an unknown type, later", [&unknown, &two, &unknown], 1, 1),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("000001.jsonl");
        fs::write(&path, lines.map(String::as_str).concat()).unwrap();
        let segment = read_segment(&path).unwrap();
        let counts = (segment.records.len(), segment.unread.len());
        assert_eq!(counts, (read, unread), "{case}");
        if unread == 0 {
            assert_eq!(segment.records[0].event, title(1, "First"), "{case}");
        }
    }
}

#[test]
fn a_damaged_line_before_a_long_line_is_still_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    let bad = line(1, &title(1, "A")).replace("\"A\"", "\"X\"");
    let long = title(1, &"x".repeat(MAX_RECORD_BYTES));
    let text = [bad, line(2, &long)].concat();
    fs::write(&path, text).unwrap();
    assert!(matches!(
        read_segment(&path),
        Err(StoreError::Corrupt { line: 1, .. })
    ));
}

#[cfg(unix)]
#[test]
fn two_names_of_one_file_are_one_segment() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("000900.jsonl");
    fs::write(&first, line(1, &title(1, "A"))).unwrap();
    for number in 901..=940 {
        let link = dir.path().join(format!("{number:06}.jsonl"));
        fs::hard_link(&first, link).unwrap();
    }
    assert_eq!(list_segments(dir.path()).unwrap(), [first]);
    let writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(writer.segment_name(), "000941.jsonl");
}

#[test]
fn a_file_of_macos_beside_a_segment_is_no_segment() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let log = data.join("log");
    let open = || {
        let clock = crate::StepClock::at(1_000_000, 1000);
        crate::Store::open(&data, &dir.path().join("cache/index.db"), clock, "owner-1")
    };
    let added = Event::BookAdded {
        book: BookId(1),
        title: "Dune".into(),
        authors: vec!["Frank Herbert".into()],
        added_at: Timestamp(5),
    };
    open().unwrap().append(vec![added]).unwrap();
    let mut beside = b"\x00\x05\x16\x07\x00\x02\x00\x00Mac OS X        ".to_vec();
    beside.extend_from_slice(b"\x00\x02com.apple.provenance\x00\x01\x0a\x7f\x02");
    fs::write(log.join("._000001.jsonl"), &beside).unwrap();

    let mut store = open().unwrap();
    store.rebuild_cache().unwrap();
    assert!(store.cache().book_exists(BookId(1)).unwrap());
    store.append(vec![title(1, "Emma")]).unwrap();
    assert_eq!(store.current_segment(), log.join("000002.jsonl"));
    assert_eq!(fs::read(log.join("._000001.jsonl")).unwrap(), beside);
}
