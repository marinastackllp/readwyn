use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use ryn_api::{BookId, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Event, SegmentWriter, Store, StoreError, log};

fn open(data_dir: &Path, cache: &Path, now: i64) -> Result<Store, StoreError> {
    Store::open(data_dir, cache, StepClock::at(now, 0), "owner-1")
}

fn added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.to_owned(),
        authors: vec!["Someone".to_owned()],
        added_at: Timestamp(5),
    }
}

fn title(book: u64, title: &str) -> Event {
    Event::TitleSet {
        book: BookId(book),
        title: title.to_owned(),
    }
}

/// The safe behavior: the writer never panics on the planted segment, and it never hands
/// out a sequence number that is not greater than a number already in the log. It either
/// refuses the log at open, or refuses the append.
#[test]
fn sec_planted_max_sequence_does_not_make_appends_silently_reuse_low_numbers() {
    let root = std::env::temp_dir().join(format!(
        "ryn-store-sec-s44-2-{}-planted-max-seq",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    let log_dir = root.join("log");
    fs::create_dir_all(&log_dir).unwrap();
    // The victim's own segment from an earlier launch.
    fs::write(
        log_dir.join("000001.jsonl"),
        log::encode_line(
            1,
            Timestamp(1_700_000_000_000),
            "owner-1",
            &title(1, "Real"),
        ),
    )
    .unwrap();
    // The planted segment: a valid line with the largest sequence number and ts 0.
    fs::write(
        log_dir.join("999999.jsonl"),
        log::encode_line(u64::MAX, Timestamp(0), "owner-1", &title(404, "planted")),
    )
    .unwrap();

    let opened = catch_unwind(AssertUnwindSafe(|| {
        SegmentWriter::open(&log_dir, "owner-1")
    }));
    let opened = match opened {
        Ok(result) => result,
        Err(_) => panic!(
            "SegmentWriter::open panicked on a planted record with seq = u64::MAX \
             (last_seq + 1 overflows; a release build wraps next_seq to 0)"
        ),
    };
    let Ok(mut writer) = opened else {
        // Refusing the log at open is a safe answer.
        return;
    };

    let appended = catch_unwind(AssertUnwindSafe(|| {
        writer.append(Timestamp(1_800_000_000_000), &[title(1, "Edited")])
    }));
    match appended {
        Err(_) => panic!("SegmentWriter::append panicked after the planted record"),
        Ok(Err(_)) => {} // Refusing the append is a safe answer.
        Ok(Ok(records)) => {
            for record in &records {
                assert!(
                    record.seq != 0 && record.seq > 1,
                    "the append reported success with seq {}, which is not greater than \
                     the planted seq u64::MAX: the cache skips it and the change vanishes",
                    record.seq
                );
            }
            panic!(
                "the append reported success after a record with seq = u64::MAX: no \
                 greater sequence number exists, so the cache skips the change"
            );
        }
    }
}

/// The writer reads only the end of the newest segment of the
/// log, so a record with a higher number in an older segment escapes it. The cache then
/// holds that number as applied. The safe behavior: the store refuses the library at open,
/// or the next change gets a number above the planted one and reaches the cache.
#[test]
fn sec_a_high_number_in_an_older_segment_does_not_make_the_cache_skip_changes() {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("library");
    let log_dir = library.join("log");
    fs::create_dir_all(&log_dir).unwrap();
    fs::write(
        log_dir.join("000001.jsonl"),
        log::encode_line(1000, Timestamp(1), "owner-1", &added(9, "Planted")),
    )
    .unwrap();
    fs::write(
        log_dir.join("000002.jsonl"),
        log::encode_line(1, Timestamp(2), "owner-1", &added(1, "Real")),
    )
    .unwrap();

    let mut store = match open(&library, &dir.path().join("cache/index.db"), 3_000) {
        Ok(store) => store,
        // Refusing the library is a safe answer.
        Err(StoreError::Invalid(_)) => return,
        Err(error) => panic!("the open failed with an unexpected error: {error}"),
    };
    let records = store.append(vec![added(3, "Middlemarch")]).unwrap();
    assert!(
        records[0].seq > 1000,
        "the change got seq {}, which is not above the planted seq 1000: the cache skips it",
        records[0].seq
    );
    assert!(
        store.cache().book_exists(BookId(3)).unwrap(),
        "the change did not reach the cache"
    );
}

/// The check of the case above must not break a sound library. docs/storage.md tells users
/// to leave the cache out of a backup, so after a restore the kept cache has applied
/// numbers that the restored log no longer holds. The store opens the library, the cache
/// shows the restored log, and the next change reaches the cache.
#[test]
fn sec_a_restored_log_under_a_newer_cache_opens_and_keeps_the_next_change() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("cache/index.db");
    let library = dir.path().join("library");
    let restored = dir.path().join("restored");
    open(&library, &cache, 1_000)
        .unwrap()
        .append(vec![added(1, "Dune")])
        .unwrap();
    // The backup holds the log as it is now.
    let backup = restored.join("log");
    fs::create_dir_all(&backup).unwrap();
    for entry in fs::read_dir(library.join("log")).unwrap() {
        let path = entry.unwrap().path();
        fs::copy(&path, backup.join(path.file_name().unwrap())).unwrap();
    }
    open(&library, &cache, 2_000)
        .unwrap()
        .append(vec![added(2, "Emma")])
        .unwrap();

    // The restored log under the newer cache.
    let mut store = open(&restored, &cache, 3_000).expect("a restored library opens");
    assert!(
        !store.cache().book_exists(BookId(2)).unwrap(),
        "the cache shows a book that the restored log does not hold"
    );
    store.append(vec![added(3, "Middlemarch")]).unwrap();
    assert!(store.cache().book_exists(BookId(1)).unwrap());
    assert!(
        store.cache().book_exists(BookId(3)).unwrap(),
        "the cache skipped the first change after the restore: its number was applied before"
    );
    drop(store);
    let store = open(&restored, &cache, 4_000).unwrap();
    assert!(store.cache().book_exists(BookId(3)).unwrap());
    assert!(!store.cache().book_exists(BookId(2)).unwrap());
}
