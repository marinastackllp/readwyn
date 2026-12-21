use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};

use ryn_api::{BookId, Timestamp};
use ryn_store::{Event, SegmentWriter, event, log};

fn title(book: u64, title: &str) -> Event {
    Event::TitleSet {
        book: BookId(book),
        title: title.to_owned(),
    }
}

/// A record with the largest sequence number in the newest segment must not panic the
/// writer at open: the next number does not exist. The writer refuses the log instead.
#[test]
fn fuzz_a_record_with_the_largest_sequence_number_does_not_panic_the_writer() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path();
    fs::write(
        log.join("000001.jsonl"),
        log::encode_line(u64::MAX, Timestamp(1), "owner-1", &title(1, "A")),
    )
    .unwrap();
    let root = dir.path().to_owned();
    let opened = catch_unwind(AssertUnwindSafe(|| {
        SegmentWriter::open(&root, "owner-1").map(|writer| writer.last_seq())
    }));
    assert!(
        opened.is_ok(),
        "SegmentWriter::open panicked on a record with seq u64::MAX"
    );
}

#[test]
fn fuzz_a_segment_with_the_largest_number_does_not_panic_the_writer() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path();
    fs::write(log.join(format!("{}.jsonl", u64::MAX)), b"").unwrap();
    let root = dir.path().to_owned();
    let opened = catch_unwind(AssertUnwindSafe(|| {
        SegmentWriter::open(&root, "owner-1").map(|writer| writer.segment_path().to_owned())
    }));
    assert!(
        opened.is_ok(),
        "SegmentWriter::open panicked on the segment {}.jsonl",
        u64::MAX
    );
}

/// A progress of 1e39 is out of the range of `f32`. If the decoder accepts it, the value
/// becomes infinity, the encoder writes it as `null`, and the rewritten record no longer
/// decodes: a compaction of the segment then makes the whole log unreadable. The decoder
/// must reject the value, or the record must read again after it was written again.
#[test]
fn fuzz_an_out_of_range_progress_survives_a_rewrite_of_the_log() {
    let raw = r#"{"type":"progress_recorded","book":1,"percent":1e39,"at":5}"#;
    let Ok(decoded) = event::decode(event::CURRENT_VERSION, raw) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    // The rewritten record is not the last one, so that the reader cannot discard it as a
    // partial write.
    let text = log::encode_line(1, Timestamp(1), "owner-1", &decoded)
        + &log::encode_line(2, Timestamp(2), "owner-1", &title(1, "A"));
    fs::write(&path, text).unwrap();
    let segment = log::read_segment(&path);
    let segment = match segment {
        Ok(segment) => segment,
        Err(error) => panic!("the rewritten record of {decoded:?} does not read: {error}"),
    };
    assert_eq!(segment.records.len(), 2);
    assert_eq!(segment.records[0].event, decoded);
}

#[test]
fn fuzz_an_out_of_range_chapter_progress_survives_a_rewrite_of_the_log() {
    let raw = r#"{"type":"annotation_set","book":42,"id":"a","kind":"highlight","text":"t","note":null,"chapter_title":null,"chapter_index":null,"chapter_progress":-1e40,"position":"p","created":null,"modified":null,"source":"kobo"}"#;
    let Ok(decoded) = event::decode(event::CURRENT_VERSION, raw) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("000001.jsonl");
    let text = log::encode_line(1, Timestamp(1), "owner-1", &decoded)
        + &log::encode_line(2, Timestamp(2), "owner-1", &title(1, "A"));
    fs::write(&path, text).unwrap();
    let segment = match log::read_segment(&path) {
        Ok(segment) => segment,
        Err(error) => panic!("the rewritten record of {decoded:?} does not read: {error}"),
    };
    assert_eq!(segment.records.len(), 2);
    assert_eq!(segment.records[0].event, decoded);
}
