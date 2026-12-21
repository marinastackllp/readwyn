use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::{BookId, BookQuery, Format, Rgb, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Clock, Event, Store};

fn clock(start: i64) -> Arc<dyn Clock> {
    StepClock::at(start, 1000)
}

struct Dirs {
    _root: tempfile::TempDir,
    data: PathBuf,
    root: PathBuf,
}

fn dirs() -> Dirs {
    let root = tempfile::tempdir().unwrap();
    Dirs {
        data: root.path().join("data"),
        root: root.path().to_owned(),
        _root: root,
    }
}

impl Dirs {
    fn cache(&self, name: &str) -> PathBuf {
        self.root.join("caches").join(format!("{name}.db"))
    }

    fn open(&self, mac: &str, start: i64) -> Store {
        Store::open(&self.data, &self.cache(mac), clock(start), "owner-1").unwrap()
    }
}

fn added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec!["X".into()],
        added_at: Timestamp(5),
    }
}

fn titles(store: &Store) -> Vec<String> {
    let mut titles: Vec<String> = store
        .cache()
        .list_books(&BookQuery::default(), store.blobs())
        .unwrap()
        .into_iter()
        .map(|b| b.title)
        .collect();
    titles.sort();
    titles
}

fn log_lines(data: &Path) -> usize {
    let mut count = 0;
    for entry in fs::read_dir(data.join("log")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "jsonl") {
            let text = fs::read_to_string(&path).unwrap();
            count += text.lines().filter(|l| !l.is_empty()).count();
        }
    }
    count
}

/// Two segments with the same length: the cache keeps the applied segments by file
/// name, so the second segment is read although the first
/// one with the same length was applied.
#[test]
fn mut_a_new_segment_of_the_same_length_as_an_applied_one_is_read() {
    let d = dirs();
    let mut laptop = d.open("laptop", 2_000_000);
    laptop.append(vec![added(1, "Aaaa")]).unwrap();
    drop(laptop);

    let mac = d.open("mac", 1_000_000);
    assert_eq!(titles(&mac), ["Aaaa"]);
    drop(mac);

    let mut laptop = d.open("laptop", 3_000_000);
    laptop.append(vec![added(2, "Bbbb")]).unwrap();
    drop(laptop);
    let first = fs::metadata(d.data.join("log/000001.jsonl")).unwrap().len();
    let second = fs::metadata(d.data.join("log/000002.jsonl")).unwrap().len();
    assert_eq!(
        first, second,
        "the test needs two segments of the same length"
    );

    let mac = d.open("mac", 4_000_000);
    assert_eq!(titles(&mac), ["Aaaa", "Bbbb"]);
}

/// A reopen without new records does not rebuild the cache: the cover colours, which a
/// rebuild drops (`docs/storage.md`), stay. The last record is older than the record
/// before it (the clock of the laptop is ahead).
#[test]
fn mut_a_reopen_without_new_records_keeps_the_cover_colours() {
    let d = dirs();
    let mut laptop = d.open("laptop", 5_000);
    laptop.append(vec![added(1, "Dune")]).unwrap();
    drop(laptop);

    let mut mac = d.open("mac", 1_000);
    let cover = mac.put_blob_bytes(b"not really a jpeg", "jpg").unwrap();
    mac.append(vec![
        added(2, "Emma"),
        Event::CoverSet {
            book: BookId(2),
            cover: Some(cover.clone()),
            origin: None,
        },
    ])
    .unwrap();
    let blue = Rgb(20, 30, 80);
    mac.cache()
        .set_cover_colors(&[(cover.file_name(), Some(blue))])
        .unwrap();
    let color_of_emma = |store: &Store| {
        store
            .cache()
            .library_3d_rows()
            .unwrap()
            .into_iter()
            .find(|r| r.id == BookId(2))
            .expect("Emma is in the library")
            .cover_color
    };
    assert_eq!(color_of_emma(&mac), Some(Some(blue)));
    drop(mac);

    let mac = d.open("mac", 9_000);
    assert_eq!(titles(&mac), ["Dune", "Emma"]);
    assert_eq!(color_of_emma(&mac), Some(Some(blue)));
}

fn three_segments_with_a_removed_book(d: &Dirs) {
    for (book, title) in [(1, "Dune"), (2, "Emma")] {
        let mut store = d.open("mac", 1_000_000);
        store.append(vec![added(book, title)]).unwrap();
    }
    let mut store = d.open("mac", 1_000_000);
    store
        .append(vec![Event::BookRemoved { book: BookId(1) }])
        .unwrap();
}

/// Each step of the compaction reports its exact share: reading the 3 segments gives
/// 15, 30, and 45 percent, writing them 60, 75, and 90, then 95 and 100.
#[test]
fn mut_compaction_reports_each_step_with_its_exact_percent() {
    let d = dirs();
    three_segments_with_a_removed_book(&d);
    let mut store = d.open("mac", 1_000_000);
    let mut seen = Vec::new();
    let report = store
        .compact_with(&mut |percent| {
            seen.push(percent);
            true
        })
        .unwrap()
        .expect("the compaction was not stopped");
    assert_eq!(report.books_purged, 1);
    assert_eq!(seen, [0, 15, 30, 45, 60, 75, 90, 95, 100]);
}

/// The last record of the log is a record of the removed book. Compaction keeps it
/// (without data), so the next launch continues the sequence numbers.
#[test]
fn mut_compaction_keeps_the_last_sequence_number_of_the_log() {
    let d = dirs();
    three_segments_with_a_removed_book(&d);
    let mut store = d.open("mac", 1_000_000);
    let report = store.compact().unwrap();
    assert_eq!(report.books_purged, 1);
    assert_eq!(report.segments_rewritten, 2);
    drop(store);

    let mut store = d.open("mac", 2_000_000);
    let records = store
        .append(vec![Event::TitleSet {
            book: BookId(2),
            title: "Emma!".into(),
        }])
        .unwrap();
    assert_eq!(records[0].seq, 4);
    assert_eq!(titles(&store), ["Emma!"]);
}

/// Compaction keeps only Emma's record and the last record of the log: a record of the
/// removed book that is the last of its segment, but not the last of the log, goes.
#[test]
fn mut_compaction_keeps_only_the_records_that_it_must_keep() {
    let d = dirs();
    three_segments_with_a_removed_book(&d);
    assert_eq!(log_lines(&d.data), 3);
    let mut store = d.open("mac", 1_000_000);
    store.compact().unwrap();
    drop(store);
    assert_eq!(log_lines(&d.data), 2);
    let first = fs::read_to_string(d.data.join("log/000001.jsonl")).unwrap();
    assert_eq!(first, "");
}

/// Two Macs write a change of the same book with the same timestamp, one after the other.
/// The change with the higher `seq` wins, in the live cache and in a rebuild.
#[test]
fn mut_a_change_with_the_timestamp_of_the_last_record_wins_by_its_seq() {
    let d = dirs();
    let mut mac = d.open("mac", 4_000);
    mac.append(vec![added(1, "Dune")]).unwrap(); // ts 4,000
    mac.append(vec![Event::TitleSet {
        book: BookId(1),
        title: "Mac".into(),
    }])
    .unwrap(); // ts 5,000
    drop(mac);

    let mut laptop = d.open("laptop", 5_000);
    laptop
        .append(vec![Event::TitleSet {
            book: BookId(1),
            title: "Laptop".into(),
        }])
        .unwrap(); // ts 5,000
    drop(laptop);

    let mac = d.open("mac", 6_000);
    let rebuilt = d.open("check", 7_000);
    assert_eq!(titles(&mac), ["Laptop"]);
    assert_eq!(titles(&rebuilt), ["Laptop"]);
}

/// A cache that equals a rebuild applies the records in the order of `seq`. A
/// `conversion_not_needed` of a lower converter version (for a PDF that converter 2 did
/// not convert) can then come after the
/// `conversion_added` of a newer converter. The newer result stays, in the live cache and
/// in a rebuild: the converted EPUB 3 stays in the file group, and the file needs no new
/// conversion.
#[test]
fn a_conversion_record_of_an_older_converter_does_not_replace_a_newer_one() {
    let d = dirs();
    let mut mac = d.open("mac", 4_000);
    let pdf = mac.put_blob_bytes(b"a pdf", "pdf").unwrap();
    let epub = mac.put_blob_bytes(b"its epub", "epub").unwrap();
    mac.append(vec![
        added(1, "Dune"),
        Event::FormatAdded {
            book: BookId(1),
            format: Format::Pdf,
            blob: pdf.clone(),
            size: 5,
            original_name: None,
        },
    ])
    .unwrap(); // ts 4,000
    mac.append(vec![Event::ConversionAdded {
        book: BookId(1),
        source: pdf.clone(),
        blob: epub,
        size: 8,
        converter: 3,
        notes: Vec::new(),
    }])
    .unwrap(); // ts 5,000
    drop(mac);

    let mut laptop = d.open("laptop", 6_000);
    laptop
        .append(vec![Event::ConversionNotNeeded {
            book: BookId(1),
            source: pdf.clone(),
            converter: 2,
        }])
        .unwrap(); // ts 6,000
    drop(laptop);

    let mac = d.open("mac", 7_000);
    let rebuilt = d.open("check", 8_000);
    for store in [&mac, &rebuilt] {
        assert!(!store.cache().needs_conversion(BookId(1), &pdf, 3).unwrap());
        let detail = store
            .cache()
            .book(BookId(1), store.blobs())
            .unwrap()
            .unwrap();
        assert_eq!(detail.files.len(), 2);
    }
}

/// The order of the log is the order of `seq`: the clock of the Mac that holds the
/// library now is behind the clock of the Mac that held it before. Its change has an older
/// `ts` and a higher `seq`, and it wins, in the cache and after a rebuild, also after a
/// reopen (`docs/storage.md`, "Write order").
#[test]
fn mut_a_record_with_an_older_ts_and_a_higher_seq_wins_in_the_cache_and_after_a_rebuild() {
    let d = dirs();
    let mut mac = d.open("mac", 100);
    mac.append(vec![added(1, "Dune")]).unwrap(); // seq 1, ts 100
    drop(mac);

    let mut laptop = d.open("laptop", 5_000);
    laptop
        .append(vec![Event::TitleSet {
            book: BookId(1),
            title: "Laptop".into(),
        }])
        .unwrap(); // seq 2, ts 5,000
    drop(laptop);

    let mut mac = d.open("mac", 1_000);
    assert_eq!(titles(&mac), ["Laptop"]);
    let records = mac
        .append(vec![Event::TitleSet {
            book: BookId(1),
            title: "Mac".into(),
        }])
        .unwrap();
    assert_eq!((records[0].seq, records[0].ts), (3, Timestamp(1_000)));
    assert_eq!(titles(&mac), ["Mac"]);
    let mut live = mac;
    let rebuilt = d.open("check", 9_000);
    assert_eq!(titles(&rebuilt), ["Mac"]);
    live.rebuild_cache().unwrap();
    assert_eq!(titles(&live), ["Mac"]);
    drop(live);

    let mac = d.open("mac", 9_000);
    assert_eq!(titles(&mac), ["Mac"]);
}
