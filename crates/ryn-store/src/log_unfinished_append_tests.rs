use super::*;
use crate::test_library::sealed;
use ryn_api::BookId;

fn title(book: u64, title: &str) -> Event {
    Event::TitleSet {
        book: BookId(book),
        title: title.to_owned(),
    }
}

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
fn an_append_that_lost_its_end_is_dropped() {
    for (kept, torn) in [(1, false), (2, false), (0, true), (1, true), (2, true)] {
        let case = format!("{kept} whole records, a part of the next one: {torn}");
        let (_dir, path) = segment_with_unfinished_append(kept, torn);
        let segment = read_segment(&path).unwrap();
        let events: Vec<_> = segment.records.into_iter().map(|r| r.event).collect();
        assert_eq!(events, [title(1, "A")], "{case}");
        assert!(segment.discarded_partial, "{case}");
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

fn newer_line(seq: u64, more: u64) -> String {
    let more = if more > 0 {
        format!(r#","more":{more}"#)
    } else {
        String::new()
    };
    let rec = format!(
        r#"{{"seq":{seq},"ts":2,"v":2,"by":"owner-1","event":{{"type":"title_set","book":1,"title":"N"}}{more}}}"#
    );
    sealed(&rec)
}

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
