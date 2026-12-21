use super::*;
use ryn_api::BookId;

fn title(book: u64, title: &str) -> Event {
    Event::TitleSet {
        book: BookId(book),
        title: title.to_owned(),
    }
}

fn ts(ms: i64) -> Timestamp {
    Timestamp(ms)
}

#[test]
fn records_have_sequence_timestamp_and_checksum() {
    let line = encode_line(7, ts(1000), "owner-1", &title(1, "A"));
    assert_eq!(
        line,
        "{\"rec\":{\"seq\":7,\"ts\":1000,\"v\":1,\"by\":\"owner-1\",\"event\":{\"type\":\"title_set\",\"book\":1,\"title\":\"A\"}},\"sum\":\""
            .to_owned()
            + &format!(
                "{:08x}",
                crc32fast::hash(
                    br#"{"seq":7,"ts":1000,"v":1,"by":"owner-1","event":{"type":"title_set","book":1,"title":"A"}}"#
                )
            )
            + "\"}\n"
    );
    let record = decode_line(line.trim_end()).unwrap();
    assert_eq!(record.seq, 7);
    assert_eq!(record.ts, ts(1000));
    assert_eq!(record.event, title(1, "A"));
}

/// Each change belongs to a person. A record names its person after `v`; a record
/// without a person does not read.
#[test]
fn a_record_names_the_person_who_made_the_change() {
    let line = encode_line(3, ts(5), "owner-1", &title(1, "A"));
    assert!(
        line.starts_with("{\"rec\":{\"seq\":3,\"ts\":5,\"v\":1,\"by\":\"owner-1\",\"event\":"),
        "{line}"
    );
    let record = decode_line(line.trim_end()).unwrap();
    assert_eq!(record.by, "owner-1");
    let rec = r#"{"seq":4,"ts":6,"v":1,"event":{"type":"title_set","book":1,"title":"B"}}"#;
    let line = format!(
        "{{\"rec\":{rec},\"sum\":\"{:08x}\"}}",
        crc32fast::hash(rec.as_bytes())
    );
    assert!(decode_line(&line).unwrap_err().contains("`by`"));
}

#[test]
fn a_writer_writes_its_person_in_each_record() {
    let dir = tempfile::tempdir().unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    let records = writer.append(ts(1), &[title(1, "A")]).unwrap();
    assert_eq!(records[0].by, "owner-1");
    let segments = read_all(dir.path()).unwrap();
    assert_eq!(segments[0].records[0].by, "owner-1");
}

#[test]
fn checksum_detects_a_changed_byte() {
    let line = encode_line(1, ts(1), "owner-1", &title(1, "A"));
    let damaged = line.replace("\"A\"", "\"B\"");
    assert_eq!(
        decode_line(damaged.trim_end()).unwrap_err(),
        "checksum mismatch"
    );
}

#[test]
fn writer_creates_no_file_until_the_first_append() {
    let dir = tempfile::tempdir().unwrap();
    let writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert!(!writer.segment_path().exists());
    assert!(!dir.path().exists() || list_segments(dir.path()).unwrap().is_empty());
}

#[test]
fn each_launch_writes_a_new_segment_and_sequence_continues() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    first
        .append(ts(1), &[title(1, "A"), title(1, "B")])
        .unwrap();
    first.append(ts(2), &[title(1, "C")]).unwrap();
    drop(first);
    let first_segment = dir.path().join("000001.jsonl");
    let before = fs::read(&first_segment).unwrap();

    let mut second = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    let records = second.append(ts(3), &[title(1, "D")]).unwrap();
    assert_eq!(records[0].seq, 4);
    assert_eq!(second.segment_path(), dir.path().join("000002.jsonl"));
    assert_eq!(fs::read(&first_segment).unwrap(), before);

    let segments = read_all(dir.path()).unwrap();
    let seqs: Vec<u64> = segments
        .iter()
        .flat_map(|s| s.records.iter().map(|r| r.seq))
        .collect();
    assert_eq!(seqs, [1, 2, 3, 4]);
}

/// A writer reads only the end of the newest segment: a large log costs no time or
/// memory at each open. A damaged record in an older segment does not stop it.
#[test]
fn a_writer_reads_only_the_end_of_the_newest_segment() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    first
        .append(ts(1), &[title(1, "A"), title(1, "B"), title(1, "C")])
        .unwrap();
    drop(first);
    let mut second = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    second.append(ts(2), &[title(1, "D")]).unwrap();
    drop(second);
    let older = dir.path().join("000001.jsonl");
    let text = fs::read_to_string(&older).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    fs::write(
        &older,
        format!("{}\nnot a record\n{}\n", lines[0], lines[2]),
    )
    .unwrap();

    let mut third = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    let records = third.append(ts(3), &[title(1, "E")]).unwrap();
    assert_eq!(records[0].seq, 5);
}

/// A newest segment with only a partial record (a crash during the first write of a
/// launch) leaves the sequence where the segment before it ended.
#[test]
fn a_newest_segment_without_a_record_continues_from_the_one_before() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    first
        .append(ts(1), &[title(1, "A"), title(1, "B")])
        .unwrap();
    drop(first);
    fs::write(dir.path().join("000002.jsonl"), "{\"rec\":{\"seq\":3").unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(writer.segment_path(), dir.path().join("000003.jsonl"));
    let records = writer.append(ts(2), &[title(1, "C")]).unwrap();
    assert_eq!(records[0].seq, 3);
}

/// The log of a library is one folder: a later writer continues the numbers of the
/// writer before it, also on another Mac, and the log reads no folder in it.
#[test]
fn the_log_is_one_folder_and_its_numbers_continue_across_writers() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    a.append(ts(5), &[title(1, "A")]).unwrap();
    assert_eq!(a.segment_path(), dir.path().join("000001.jsonl"));
    drop(a);
    // A folder in the log: the list leaves it out.
    let folder = dir.path().join("dev-b");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("000009.jsonl"),
        encode_line(9, ts(9), "owner-1", &title(1, "Elsewhere")),
    )
    .unwrap();
    let mut b = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    // The new record is older than the record before it: the order is the order of
    // `seq`, not of `ts`.
    let records = b.append(ts(1), &[title(1, "B")]).unwrap();
    assert_eq!(records[0].seq, 2);
    assert_eq!(b.segment_path(), dir.path().join("000002.jsonl"));
    let segments = read_all(dir.path()).unwrap();
    assert_eq!(segments.len(), 2);
    let titles: Vec<Event> = in_order(&segments).into_iter().map(|r| r.event).collect();
    assert_eq!(titles, [title(1, "A"), title(1, "B")]);
}

/// The order of the log is the order of `seq`, also if the segments hold the numbers
/// in another order. Records with the same number keep the order of the segments.
#[test]
fn the_records_of_the_log_are_in_the_order_of_seq() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("000001.jsonl"),
        [
            encode_line(3, ts(1), "owner-1", &title(1, "C")),
            encode_line(1, ts(3), "owner-1", &title(1, "A")),
        ]
        .concat(),
    )
    .unwrap();
    fs::write(
        dir.path().join("000002.jsonl"),
        [
            encode_line(2, ts(2), "owner-1", &title(1, "B")),
            encode_line(3, ts(0), "owner-1", &title(1, "C2")),
        ]
        .concat(),
    )
    .unwrap();
    let segments = read_all(dir.path()).unwrap();
    let order: Vec<(u64, Event)> = in_order(&segments)
        .into_iter()
        .map(|r| (r.seq, r.event))
        .collect();
    assert_eq!(
        order,
        [
            (1, title(1, "A")),
            (2, title(1, "B")),
            (3, title(1, "C")),
            (3, title(1, "C2")),
        ]
    );
    // The offset of each line, for the cache to find the records after a length.
    let first = &segments[0];
    let line = encode_line(3, ts(1), "owner-1", &title(1, "C")).len() as u64;
    assert_eq!(first.offsets, [0, line]);
}

/// Segment 1,000,000 has seven digits: the list orders it after 999,999.
#[test]
fn segments_are_in_the_order_of_their_numbers() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["1000000.jsonl", "999999.jsonl", "000002.jsonl"] {
        fs::write(dir.path().join(name), "").unwrap();
    }
    let names: Vec<String> = list_segments(dir.path())
        .unwrap()
        .iter()
        .map(|p| p.file_name().unwrap().to_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["000002.jsonl", "999999.jsonl", "1000000.jsonl"]);
}

/// The writer gives the length of its segment after each append, for the cache to
/// record what it applied.
#[test]
fn the_writer_gives_the_length_of_its_segment() {
    let dir = tempfile::tempdir().unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(writer.segment_len(), 0);
    assert_eq!(writer.segment_name(), "000001.jsonl");
    writer.append(ts(1), &[title(1, "A")]).unwrap();
    let len = fs::metadata(writer.segment_path()).unwrap().len();
    assert_eq!(writer.segment_len(), len);
    writer.append(ts(2), &[title(1, "B")]).unwrap();
    assert_eq!(
        writer.segment_len(),
        fs::metadata(writer.segment_path()).unwrap().len()
    );
    writer.rotate();
    assert_eq!(writer.segment_len(), 0);
    assert_eq!(writer.segment_name(), "000002.jsonl");
}

#[test]
fn partial_last_record_is_discarded_and_the_file_is_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    writer.append(ts(1), &[title(1, "A")]).unwrap();
    let path = writer.segment_path().to_owned();
    drop(writer);
    // A crash in the middle of the second write.
    let full = encode_line(2, ts(2), "owner-1", &title(1, "B"));
    let mut file = OpenOptions::new().append(true).open(&path).unwrap();
    file.write_all(&full.as_bytes()[..full.len() / 2]).unwrap();
    drop(file);
    let damaged = fs::read(&path).unwrap();

    let segment = read_segment(&path).unwrap();
    assert!(segment.discarded_partial);
    assert_eq!(segment.records.len(), 1);
    assert_eq!(fs::read(&path).unwrap(), damaged);

    // The next launch reuses the discarded sequence number in a new segment.
    let mut next = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(next.append(ts(3), &[title(1, "C")]).unwrap()[0].seq, 2);
    assert_eq!(fs::read(&path).unwrap(), damaged);
}

#[test]
fn last_record_with_bad_checksum_is_discarded() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let good = encode_line(1, ts(1), "owner-1", &title(1, "A"));
    let bad = encode_line(2, ts(2), "owner-1", &title(1, "B")).replace("\"B\"", "\"X\"");
    fs::write(&path, format!("{good}{bad}")).unwrap();
    let segment = read_segment(&path).unwrap();
    assert!(segment.discarded_partial);
    assert_eq!(segment.records.len(), 1);
}

#[test]
fn damaged_record_before_the_last_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let bad = encode_line(1, ts(1), "owner-1", &title(1, "A")).replace("\"A\"", "\"X\"");
    let good = encode_line(2, ts(2), "owner-1", &title(1, "B"));
    fs::write(&path, format!("{bad}{good}")).unwrap();
    assert!(matches!(
        read_segment(&path),
        Err(StoreError::Corrupt { line: 1, .. })
    ));
}

#[test]
fn newer_record_version_is_rejected() {
    let rec = r#"{"seq":1,"ts":1,"v":99,"by":"owner-1","event":{"type":"title_set","book":1,"title":"A"}}"#;
    let line = format!(
        "{{\"rec\":{rec},\"sum\":\"{:08x}\"}}",
        crc32fast::hash(rec.as_bytes())
    );
    assert!(decode_line(&line).unwrap_err().contains("version 99"));
}

/// The largest sequence number has no successor: the writer refuses the log at open,
/// so that no later record wraps to a number that the cache already applied.
#[test]
fn a_writer_refuses_a_log_that_ends_at_the_largest_sequence_number() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path();
    fs::write(
        log.join("000001.jsonl"),
        encode_line(u64::MAX, ts(1), "owner-1", &title(1, "A")),
    )
    .unwrap();
    assert!(matches!(
        SegmentWriter::open(dir.path(), "owner-1"),
        Err(StoreError::Invalid(_))
    ));
}

#[test]
fn an_append_past_the_largest_sequence_number_fails() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path();
    fs::write(
        log.join("000001.jsonl"),
        encode_line(u64::MAX - 1, ts(1), "owner-1", &title(1, "A")),
    )
    .unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(writer.last_seq(), u64::MAX - 1);
    assert!(matches!(
        writer.append(ts(2), &[title(1, "B")]),
        Err(StoreError::Invalid(_))
    ));
    assert!(!writer.segment_path().exists());
    assert_eq!(writer.last_seq(), u64::MAX - 1);
}

/// A number from outside the newest segment raises the next number, a lower one
/// changes nothing, and the largest number has no successor.
#[test]
fn a_writer_continues_after_a_higher_number_of_an_older_segment() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path();
    fs::write(
        log.join("000001.jsonl"),
        encode_line(1000, ts(1), "owner-1", &title(1, "A")),
    )
    .unwrap();
    fs::write(
        log.join("000002.jsonl"),
        encode_line(2, ts(2), "owner-1", &title(1, "B")),
    )
    .unwrap();
    let mut writer = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(writer.last_seq(), 2);
    writer.continue_after(1).unwrap();
    assert_eq!(writer.last_seq(), 2);
    writer.continue_after(1000).unwrap();
    assert_eq!(writer.last_seq(), 1000);
    let records = writer.append(ts(3), &[title(1, "C")]).unwrap();
    assert_eq!(records[0].seq, 1001);
    assert!(matches!(
        writer.continue_after(u64::MAX),
        Err(StoreError::Invalid(_))
    ));
    assert_eq!(writer.last_seq(), 1001);
}

#[test]
fn a_writer_refuses_a_log_that_ends_at_the_largest_segment_number() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path();
    fs::write(log.join(format!("{}.jsonl", u64::MAX)), b"").unwrap();
    assert!(matches!(
        SegmentWriter::open(dir.path(), "owner-1"),
        Err(StoreError::Invalid(_))
    ));
}

/// The log reads only regular files. A FIFO would make the open wait for ever; a link
/// can point at `/dev/zero` or into another library. The writer numbers its segment
/// after every entry, also after the ones that the list leaves out.
#[cfg(unix)]
#[test]
fn the_log_leaves_out_links_and_entries_that_are_not_regular_files() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let mut writer = SegmentWriter::open(&log, "owner-1").unwrap();
    writer.append(ts(1), &[title(1, "A")]).unwrap();
    drop(writer);
    let status = std::process::Command::new("mkfifo")
        .arg(log.join("000002.jsonl"))
        .status()
        .unwrap();
    assert!(status.success());
    std::os::unix::fs::symlink("/dev/zero", log.join("000003.jsonl")).unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let mut other = SegmentWriter::open(elsewhere.path(), "owner-1").unwrap();
    other.append(ts(1), &[title(2, "X")]).unwrap();
    std::os::unix::fs::symlink(
        elsewhere.path().join("000001.jsonl"),
        log.join("000004.jsonl"),
    )
    .unwrap();

    assert_eq!(list_segments(&log).unwrap(), [log.join("000001.jsonl")]);
    assert_eq!(read_all(&log).unwrap().len(), 1);
    assert!(read_segment(&log.join("000002.jsonl")).is_err());
    assert!(read_segment(&log.join("000003.jsonl")).is_err());

    let mut writer = SegmentWriter::open(&log, "owner-1").unwrap();
    assert_eq!(writer.segment_path(), log.join("000005.jsonl"));
    assert_eq!(writer.append(ts(2), &[title(1, "B")]).unwrap()[0].seq, 2);

    // The writer does not write through a link for the log folder.
    let link = dir.path().join("log-link");
    std::os::unix::fs::symlink(elsewhere.path(), &link).unwrap();
    assert!(matches!(
        SegmentWriter::open(&link, "owner-1"),
        Err(StoreError::Invalid(_))
    ));
}
