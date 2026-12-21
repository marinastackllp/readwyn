//! A synced folder can hold a log of 100,000 segments. The open lists the log folder
//! once, reads each segment once, on several threads, and gives the cache of a read on
//! one thread (`docs/security.md`, "Local storage").

use std::cell::Cell;

use ryn_api::BookQuery;

use super::*;
use crate::log::encode_line;

/// More segments than `log::read_each` reads on the calling thread.
const MANY: u64 = 600;

struct Dirs {
    _root: tempfile::TempDir,
    data: PathBuf,
    cache: PathBuf,
}

fn dirs() -> Dirs {
    let root = tempfile::tempdir().unwrap();
    let dirs = Dirs {
        data: root.path().join("data"),
        cache: root.path().join("cache/index.db"),
        _root: root,
    };
    fs::create_dir_all(dirs.data.join("log")).unwrap();
    dirs
}

fn open(d: &Dirs) -> Result<Store, StoreError> {
    Store::open(&d.data, &d.cache, Arc::new(SystemClock), "owner-1")
}

fn line(seq: u64, event: &Event) -> String {
    encode_line(seq, Timestamp(1), "other-mac", event)
}

fn added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.to_owned(),
        authors: vec!["Zoo Author".to_owned()],
        added_at: Timestamp(1),
    }
}

fn title(book: u64, title: &str) -> Event {
    Event::TitleSet {
        book: BookId(book),
        title: title.to_owned(),
    }
}

fn write_segment(d: &Dirs, number: u64, text: &str) {
    let path = d.data.join("log").join(format!("{number:06}.jsonl"));
    fs::write(path, text).unwrap();
}

fn titles(store: &Store) -> Vec<String> {
    store
        .cache()
        .list_books(&BookQuery::default(), store.blobs())
        .unwrap()
        .into_iter()
        .map(|b| b.title)
        .collect()
}

fn listings() -> usize {
    log::LISTINGS.with(Cell::get)
}

#[test]
fn an_open_lists_the_log_folder_once() {
    let d = dirs();
    for n in 1..=3 {
        write_segment(&d, n, &line(n, &added(n, &format!("Book {n}"))));
    }
    let before = listings();
    let store = open(&d).unwrap();
    assert_eq!(listings() - before, 1, "an open with a fresh cache");
    assert_eq!(store.cache().applied().unwrap(), 3);
    drop(store);
    let before = listings();
    let store = open(&d).unwrap();
    assert_eq!(listings() - before, 1, "an open with the cache");
    assert_eq!(titles(&store).len(), 3);
}

/// The segments read on several threads. The cache equals a rebuild: the numbers apply in
/// their order across the segments, and a number that a later segment repeats keeps the
/// record of the first segment.
#[test]
fn a_log_of_many_segments_gives_the_cache_of_its_order() {
    let d = dirs();
    write_segment(&d, 1, &line(1, &added(1, "Start")));
    // Segment 2 holds number MANY, the last segment number 2: the numbers fall.
    for n in 2..=MANY {
        let seq = MANY + 2 - n;
        write_segment(&d, n, &line(seq, &title(1, &format!("T{seq}"))));
    }
    // A later copy of the highest number: the cache keeps the first.
    write_segment(&d, MANY + 1, &line(MANY, &title(1, "Copy")));
    let mut store = open(&d).unwrap();
    assert_eq!(titles(&store), [format!("T{MANY}")]);
    assert_eq!(store.cache().applied().unwrap(), MANY);
    let marks = store.cache().applied_segments().unwrap();
    assert_eq!(marks.len() as u64, MANY + 1);
    let records = store.append(vec![title(1, "Next")]).unwrap();
    assert_eq!(records[0].seq, MANY + 1);

    store.rebuild_cache().unwrap();
    assert_eq!(titles(&store), ["Next"]);
    assert_eq!(store.cache().applied().unwrap(), MANY + 1);
    drop(store);
    // The marks hold every segment: the next open reads none again.
    let store = open(&d).unwrap();
    assert_eq!(titles(&store), ["Next"]);
}

/// Of two damaged segments, the error names the first in the order of the log, as a read
/// on one thread does.
#[test]
fn the_error_of_many_segments_is_the_first_in_their_order() {
    let d = dirs();
    for n in 1..=MANY {
        let mut text = line(n, &title(1, &format!("T{n}")));
        if n == 100 || n == 500 {
            text = text.replace(&format!("\"T{n}\""), "\"X\"");
            text.push_str(&line(n + 10_000, &title(1, "After")));
        }
        write_segment(&d, n, &text);
    }
    let error = open(&d)
        .err()
        .expect("a damaged record in the middle of a segment");
    match error {
        StoreError::Corrupt { path, line, .. } => {
            assert!(path.ends_with("000100.jsonl"), "{}", path.display());
            assert_eq!(line, 1);
        }
        other => panic!("{other}"),
    }
}
