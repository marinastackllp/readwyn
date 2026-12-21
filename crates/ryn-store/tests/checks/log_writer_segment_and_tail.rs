use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use ryn_api::{BookId, Timestamp};
use ryn_store::{Event, SegmentWriter, log};

fn temp_root(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "ryn-store-mut-m02-log-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn title(book: u64, title: &str) -> Event {
    Event::TitleSet {
        book: BookId(book),
        title: title.to_owned(),
    }
}

#[test]
fn mut_a_writer_writes_its_segment_into_the_log_folder() {
    let root = temp_root("segment");
    let writer = SegmentWriter::open(&root, "owner-1").unwrap();
    assert_eq!(writer.segment_path(), root.join("000001.jsonl"));
    assert_eq!(writer.segment_name(), "000001.jsonl");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn mut_last_seq_is_the_number_of_the_last_record() {
    let root = temp_root("last-seq");
    let mut writer = SegmentWriter::open(&root, "owner-1").unwrap();
    assert_eq!(writer.last_seq(), 0);
    let records = writer
        .append(Timestamp(1), &[title(1, "A"), title(1, "B")])
        .unwrap();
    assert_eq!(records.last().unwrap().seq, 2);
    assert_eq!(writer.last_seq(), 2);
    drop(writer);
    let writer = SegmentWriter::open(&root, "owner-1").unwrap();
    assert_eq!(writer.last_seq(), 2);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn mut_a_good_append_leaves_the_writer_sure() {
    let root = temp_root("sure");
    let mut writer = SegmentWriter::open(&root, "owner-1").unwrap();
    assert!(!writer.take_unsure());
    writer.append(Timestamp(1), &[title(1, "A")]).unwrap();
    assert!(!writer.take_unsure());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn mut_a_log_root_that_is_a_file_is_an_error() {
    let root = temp_root("file-root");
    assert!(log::list_segments(&root.join("absent")).unwrap().is_empty());
    let file = root.join("log");
    fs::write(&file, b"not a folder").unwrap();
    assert!(log::list_segments(&file).is_err());
    assert!(log::read_all(&file).is_err());
    assert!(SegmentWriter::open(&file, "owner-1").is_err());
    let _ = fs::remove_dir_all(&root);
}

/// A crash in the middle of a record of more than 64 KiB leaves no newline in the last
/// 64 KiB of the segment. The writer reads further back and finds the last record.
#[test]
fn mut_a_partial_tail_longer_than_the_first_chunk_does_not_stop_a_writer() {
    let root = temp_root("long-tail");
    let mut first = SegmentWriter::open(&root, "owner-1").unwrap();
    first
        .append(Timestamp(1), &[title(1, "A"), title(1, "B")])
        .unwrap();
    let path = first.segment_path().to_owned();
    drop(first);
    let mut file = OpenOptions::new().append(true).open(&path).unwrap();
    file.write_all(&vec![b'x'; 200 * 1024]).unwrap();
    drop(file);

    let mut writer = SegmentWriter::open(&root, "owner-1").unwrap();
    assert_eq!(writer.last_seq(), 2);
    let records = writer.append(Timestamp(2), &[title(1, "C")]).unwrap();
    assert_eq!(records[0].seq, 3);

    let segment = log::read_segment(&path).unwrap();
    assert!(segment.discarded_partial);
    assert_eq!(segment.records.len(), 2);
    let _ = fs::remove_dir_all(&root);
}
