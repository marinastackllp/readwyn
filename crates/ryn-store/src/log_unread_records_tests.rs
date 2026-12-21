//! A complete record with a good checksum that this app cannot read (a record of a newer
//! build: a type that this app does not know, or a newer record format) is kept and
//! skipped at any place in a segment. It holds its sequence number (`docs/storage.md`,
//! "Log").

use super::*;
use ryn_api::BookId;

fn title(seq: u64, book: u64, title: &str) -> String {
    encode_line(
        seq,
        Timestamp(1),
        "owner-1",
        &Event::TitleSet {
            book: BookId(book),
            title: title.to_owned(),
        },
    )
}

/// One line of a newer build with a good checksum: a record of the type `kind`, which this
/// app does not know, with `more` records of its append after it.
fn unknown_line(seq: u64, kind: &str, more: u64) -> String {
    let more = if more > 0 {
        format!(r#","more":{more}"#)
    } else {
        String::new()
    };
    let rec = format!(
        r#"{{"seq":{seq},"ts":2,"v":1,"by":"owner-1","event":{{"type":"{kind}","book":1,"mood":"calm"}}{more}}}"#
    );
    format!(
        "{{\"rec\":{rec},\"sum\":\"{:08x}\"}}\n",
        crc32fast::hash(rec.as_bytes())
    )
}

fn segment(lines: &[String]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    fs::write(&path, lines.concat()).unwrap();
    (dir, path)
}

#[test]
fn a_record_of_an_unknown_type_in_the_middle_of_a_segment_is_kept_and_skipped() {
    let unknown = unknown_line(2, "mood_set", 0);
    let first = title(1, 1, "A");
    let (_dir, path) = segment(&[first.clone(), unknown.clone(), title(3, 1, "C")]);
    let segment = read_segment(&path).unwrap();
    assert_eq!(
        segment.records.iter().map(|r| r.seq).collect::<Vec<_>>(),
        [1, 3]
    );
    assert!(!segment.discarded_partial);
    assert_eq!(
        segment.unread,
        [UnreadRecord {
            seq: 2,
            offset: first.len() as u64,
            line: unknown.trim_end().to_owned(),
        }]
    );
    assert_eq!(last_seq_in(&path).unwrap(), Some(3));
}

#[test]
fn a_record_of_a_newer_format_at_the_start_of_a_segment_is_kept_and_skipped() {
    let rec = r#"{"seq":1,"ts":2,"v":2,"by":"owner-1","event":{"type":"title_set","book":1}}"#;
    let newer = format!(
        "{{\"rec\":{rec},\"sum\":\"{:08x}\"}}\n",
        crc32fast::hash(rec.as_bytes())
    );
    let (_dir, path) = segment(&[newer, title(2, 1, "B")]);
    let segment = read_segment(&path).unwrap();
    assert_eq!(segment.records.len(), 1);
    assert_eq!(
        segment.unread.iter().map(|u| u.seq).collect::<Vec<_>>(),
        [1]
    );
}

#[test]
fn many_unknown_records_keep_their_order() {
    let (_dir, path) = segment(&[
        unknown_line(1, "a_set", 0),
        title(2, 1, "B"),
        unknown_line(3, "b_set", 0),
        unknown_line(4, "c_set", 0),
        title(5, 1, "E"),
    ]);
    let segment = read_segment(&path).unwrap();
    assert_eq!(
        segment.unread.iter().map(|u| u.seq).collect::<Vec<_>>(),
        [1, 3, 4]
    );
    assert!(segment.unread.windows(2).all(|w| w[0].offset < w[1].offset));
}

/// An unknown record that a segment repeats is kept once, as a record that reads.
#[test]
fn a_repeated_unknown_record_is_kept_once() {
    let unknown = unknown_line(2, "mood_set", 0);
    let (_dir, path) = segment(&[
        title(1, 1, "A"),
        unknown.clone(),
        unknown.clone(),
        title(3, 1, "C"),
        unknown,
    ]);
    let segment = read_segment(&path).unwrap();
    assert_eq!(segment.unread.len(), 1);
    assert_eq!(segment.records.len(), 2);
}

/// An unknown record in an append whose last records are missing goes with the append.
#[test]
fn an_unknown_record_of_an_unfinished_append_is_dropped() {
    let (_dir, path) = segment(&[
        title(1, 1, "A"),
        unknown_line(2, "mood_set", 2),
        // The records 3 and 4 of the append are missing after this one.
        encode_line_of_append(
            3,
            Timestamp(1),
            "owner-1",
            &Event::TitleSet {
                book: BookId(1),
                title: "C".into(),
            },
            1,
        ),
    ]);
    let segment = read_segment(&path).unwrap();
    assert_eq!(segment.records.len(), 1);
    assert!(segment.unread.is_empty());
    assert!(segment.discarded_partial);
}

/// An unknown record in the middle of a whole append is part of the append: the append
/// reads.
#[test]
fn an_unknown_record_in_a_whole_append_keeps_the_append() {
    let event = |title: &str| Event::TitleSet {
        book: BookId(1),
        title: title.into(),
    };
    let (_dir, path) = segment(&[
        encode_line_of_append(1, Timestamp(1), "owner-1", &event("A"), 2),
        unknown_line(2, "mood_set", 1),
        encode_line_of_append(3, Timestamp(1), "owner-1", &event("C"), 0),
    ]);
    let segment = read_segment(&path).unwrap();
    assert_eq!(segment.records.len(), 2);
    assert_eq!(segment.unread.len(), 1);
    assert!(!segment.discarded_partial);
}

/// A line with a bad checksum before the last line is still damage: the segment does not
/// read.
#[test]
fn a_bad_checksum_in_the_middle_is_still_an_error() {
    let bad = unknown_line(2, "mood_set", 0).replace("calm", "wild");
    let (_dir, path) = segment(&[title(1, 1, "A"), bad, title(3, 1, "C")]);
    assert!(matches!(
        read_segment(&path),
        Err(StoreError::Corrupt { line: 2, .. })
    ));
}
