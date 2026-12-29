use super::*;
use crate::test_library::sealed;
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

fn unknown_line(seq: u64, kind: &str, more: u64) -> String {
    let more = if more > 0 {
        format!(r#","more":{more}"#)
    } else {
        String::new()
    };
    let rec = format!(
        r#"{{"seq":{seq},"ts":2,"v":1,"by":"owner-1","event":{{"type":"{kind}","book":1,"mood":"calm"}}{more}}}"#
    );
    sealed(&rec)
}

fn segment(lines: &[String]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    fs::write(&path, lines.concat()).unwrap();
    (dir, path)
}

#[test]
fn a_record_of_an_unknown_type_in_the_middle_of_a_segment_is_kept_and_skipped() {
    let lines = [
        title(1, 1, "A"),
        unknown_line(2, "mood_set", 0),
        title(3, 1, "C"),
        unknown_line(4, "weather_set", 0),
        unknown_line(5, "mood_set", 0),
        title(6, 1, "F"),
    ];
    let (_dir, path) = segment(&lines);
    let segment = read_segment(&path).unwrap();
    let read: Vec<u64> = segment.records.iter().map(|r| r.seq).collect();
    assert_eq!(read, [1, 3, 6]);
    assert!(!segment.discarded_partial);
    let unread = |seq: usize| UnreadRecord {
        seq: seq as u64,
        offset: lines[..seq - 1].concat().len() as u64,
        line: lines[seq - 1].trim_end().to_owned(),
    };
    assert_eq!(segment.unread, [unread(2), unread(4), unread(5)]);
    assert_eq!(last_seq_in(&path).unwrap(), Some(6));
}

#[test]
fn a_record_of_a_newer_format_at_the_start_of_a_segment_is_kept_and_skipped() {
    for (case, rec) in [
        (
            "a title without its text",
            r#"{"seq":1,"ts":2,"v":2,"by":"owner-1","event":{"type":"title_set","book":1}}"#,
        ),
        (
            "only the version is newer",
            r#"{"seq":1,"ts":2,"v":2,"by":"owner-1","event":{"type":"title_set","book":1,"title":"A"}}"#,
        ),
        (
            "no person",
            r#"{"seq":1,"ts":2,"v":1,"event":{"type":"title_set","book":1,"title":"A"}}"#,
        ),
    ] {
        let (_dir, path) = segment(&[sealed(rec), title(2, 1, "B")]);
        let segment = read_segment(&path).unwrap();
        let read: Vec<u64> = segment.records.iter().map(|r| r.seq).collect();
        let unread: Vec<u64> = segment.unread.iter().map(|u| u.seq).collect();
        assert_eq!((read, unread), (vec![2], vec![1]), "{case}");
    }
}

#[test]
fn an_unknown_record_of_an_unfinished_append_is_dropped() {
    let (_dir, path) = segment(&[
        title(1, 1, "A"),
        unknown_line(2, "mood_set", 2),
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
