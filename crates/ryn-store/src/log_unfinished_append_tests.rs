//! An append whose last records are missing (a write that stopped in the middle) counts as
//! not written: the reader drops all its records, so a step is all or nothing
//! (`docs/storage.md`, "Write order").

use super::*;
use ryn_api::BookId;

fn title(book: u64, title: &str) -> Event {
    Event::TitleSet {
        book: BookId(book),
        title: title.to_owned(),
    }
}

/// A segment with one whole append of one record, then the first `kept` lines of an append
/// of three records, then the first half of the next line if `torn`.
fn segment_with_unfinished_append(kept: usize, torn: bool) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    writer.append(Timestamp(1), &[title(1, "A")]).unwrap();
    let start = writer.segment_len() as usize;
    writer
        .append(Timestamp(2), &[title(1, "B"), title(2, "C"), title(3, "D")])
        .unwrap();
    let path = writer.segment_path().to_owned();
    drop(writer);
    let bytes = fs::read(&path).unwrap();
    let lines: Vec<&[u8]> = bytes[start..].split_inclusive(|b| *b == b'\n').collect();
    let mut cut = start + lines[..kept].iter().map(|l| l.len()).sum::<usize>();
    if torn {
        cut += lines[kept].len() / 2;
    }
    fs::write(&path, &bytes[..cut]).unwrap();
    (dir, path)
}

#[test]
fn a_whole_append_of_many_records_reads_whole() {
    let (_dir, path) = segment_with_unfinished_append(3, false);
    let segment = read_segment(&path).unwrap();
    assert_eq!(segment.records.len(), 4);
    assert!(!segment.discarded_partial);
}

#[test]
fn an_append_cut_after_a_whole_record_is_dropped() {
    for kept in [1, 2] {
        let (_dir, path) = segment_with_unfinished_append(kept, false);
        let segment = read_segment(&path).unwrap();
        assert_eq!(segment.records.len(), 1, "kept {kept}");
        assert_eq!(segment.records[0].event, title(1, "A"));
        assert!(segment.discarded_partial);
    }
}

#[test]
fn an_append_cut_inside_a_record_is_dropped() {
    for kept in [0, 1, 2] {
        let (_dir, path) = segment_with_unfinished_append(kept, true);
        let segment = read_segment(&path).unwrap();
        assert_eq!(segment.records.len(), 1, "kept {kept}");
        assert!(segment.discarded_partial);
    }
}

#[test]
fn the_next_launch_reuses_the_numbers_of_a_dropped_append() {
    let (dir, path) = segment_with_unfinished_append(2, true);
    let damaged = fs::read(&path).unwrap();
    let mut next = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(
        next.append(Timestamp(3), &[title(1, "E")]).unwrap()[0].seq,
        2
    );
    assert_eq!(fs::read(&path).unwrap(), damaged);
}

#[test]
fn a_record_of_one_event_has_no_count_of_more_records() {
    let line = encode_line(7, Timestamp(1000), "owner-1", &title(1, "A"));
    assert!(!line.contains("\"more\""), "{line}");
}

/// One line as a newer Readwyn writes it: record format version 2 with a good checksum, a
/// record of an append with `more` records after it.
fn newer_line(seq: u64, more: u64) -> String {
    let more = if more > 0 {
        format!(r#","more":{more}"#)
    } else {
        String::new()
    };
    let rec = format!(
        r#"{{"seq":{seq},"ts":2,"v":2,"by":"owner-1","event":{{"type":"title_set","book":1,"title":"N"}}{more}}}"#
    );
    format!(
        "{{\"rec\":{rec},\"sum\":\"{:08x}\"}}\n",
        crc32fast::hash(rec.as_bytes())
    )
}

/// A segment with one whole append of one record, then the lines `newer`.
fn segment_with_newer_lines(newer: &[String]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    writer.append(Timestamp(1), &[title(1, "A")]).unwrap();
    let path = writer.segment_path().to_owned();
    drop(writer);
    let mut bytes = fs::read(&path).unwrap();
    for line in newer {
        bytes.extend_from_slice(line.as_bytes());
    }
    fs::write(&path, &bytes).unwrap();
    (dir, path)
}

#[test]
fn a_newer_last_record_of_a_whole_append_holds_its_number() {
    let (_dir, path) = segment_with_newer_lines(&[newer_line(2, 0)]);
    let segment = read_segment(&path).unwrap();
    assert_eq!(segment.records.len(), 1);
    assert_eq!(
        segment.unread.iter().map(|u| u.seq).collect::<Vec<_>>(),
        [2]
    );
    assert!(!segment.discarded_partial);
    assert_eq!(last_seq_in(&path).unwrap(), Some(2));
}

#[test]
fn a_newer_last_record_of_an_unfinished_append_is_dropped() {
    let (_dir, path) = segment_with_newer_lines(&[newer_line(2, 1)]);
    let segment = read_segment(&path).unwrap();
    assert_eq!(segment.records.len(), 1);
    assert!(segment.unread.is_empty());
    assert!(segment.discarded_partial);
    assert_eq!(last_seq_in(&path).unwrap(), Some(1));
    assert_eq!(last_seq_forward(&path).unwrap(), Some(1));
}
