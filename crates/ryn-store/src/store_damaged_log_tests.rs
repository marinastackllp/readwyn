use super::*;
use crate::test_library::{Dirs, added, dirs, files, files_made_old, open, titles, try_open};

const STOPPED: &str = ".tmp-99999999-0";

fn library_of_two_segments() -> Dirs {
    let d = dirs();
    for (book, title) in [(1, "Dune"), (2, "Emma")] {
        open(&d).append(vec![added(book, title)]).unwrap();
    }
    d
}

/// A compaction that stopped after its commit point: it gives the first segment new bytes.
fn compaction_that_stopped(d: &Dirs, rewritten: &[u8]) {
    let log = d.data.join("log");
    fs::write(log.join(STOPPED), rewritten).unwrap();
    let commit = Commit {
        at: Timestamp(42_000),
        renames: vec![(STOPPED.into(), "000001.jsonl".into())],
        blobs: Vec::new(),
    };
    fs::write(log.join(COMMIT_FILE), serde_json::to_vec(&commit).unwrap()).unwrap();
}

#[track_caller]
fn assert_stays_as_it_is(d: &Dirs) {
    let before = files_made_old(&d.data);
    let opened = try_open(d).map(drop);
    assert!(
        matches!(opened, Err(StoreError::Corrupt { .. })),
        "{opened:?}"
    );
    assert_eq!(files(&d.data), before);
}

#[test]
fn a_damaged_log_keeps_the_files_of_a_compaction_that_stopped() {
    let d = library_of_two_segments();
    let log = d.data.join("log");
    let whole = fs::read(log.join("000001.jsonl")).unwrap();
    compaction_that_stopped(&d, &whole);
    fs::write(log.join("000002.jsonl"), "damaged\ndamaged\n").unwrap();
    assert_stays_as_it_is(&d);
}

#[test]
fn a_damaged_new_segment_of_a_compaction_takes_no_place_of_a_whole_one() {
    let d = library_of_two_segments();
    compaction_that_stopped(&d, b"damaged\ndamaged\n");
    assert_stays_as_it_is(&d);
}

#[test]
fn a_compaction_that_stopped_still_replaces_a_damaged_segment() {
    let d = library_of_two_segments();
    let segment = d.data.join("log").join("000001.jsonl");
    let whole = fs::read(&segment).unwrap();
    compaction_that_stopped(&d, &whole);
    fs::write(&segment, "damaged\ndamaged\n").unwrap();
    assert_eq!(titles(&open(&d)), ["Dune", "Emma"]);
}

#[cfg(unix)]
#[test]
fn a_damaged_log_keeps_the_temporary_files_of_a_process_that_stopped() {
    let d = library_of_two_segments();
    let log = d.data.join("log");
    fs::write(log.join("000003.jsonl"), "damaged\ndamaged\n").unwrap();
    fs::write(d.data.join(STOPPED), "part").unwrap();
    fs::write(log.join(STOPPED), "part").unwrap();
    assert_stays_as_it_is(&d);

    fs::remove_file(log.join("000003.jsonl")).unwrap();
    drop(open(&d));
    assert!(!d.data.join(STOPPED).exists());
    assert!(!log.join(STOPPED).exists());
}

/// As on a full disk: the cache does not open.
#[cfg(unix)]
#[test]
fn a_cache_that_does_not_open_leaves_no_temporary_file_of_a_whole_library() {
    let d = library_of_two_segments();
    let stopped = [d.data.join(STOPPED), d.data.join("log").join(STOPPED)];
    for file in &stopped {
        fs::write(file, "part").unwrap();
    }
    let cache_folder = d.cache.parent().unwrap();
    fs::remove_dir_all(cache_folder).unwrap();
    fs::write(cache_folder, "a file in the place of the folder").unwrap();
    assert!(try_open(&d).is_err());
    assert!(stopped.iter().all(|file| !file.exists()));
}

#[cfg(unix)]
#[test]
fn a_library_that_opens_from_its_cache_keeps_the_files_of_its_damaged_log() {
    let d = library_of_two_segments();
    let segment = d.data.join("log").join("000001.jsonl");
    let length = fs::metadata(&segment).unwrap().len() as usize;
    let damaged = "damaged\ndamaged\n".repeat(length)[..length].to_owned();
    fs::write(&segment, damaged).unwrap();
    fs::write(d.data.join("log").join(STOPPED), "part").unwrap();
    let before = files_made_old(&d.data);
    assert_eq!(titles(&open(&d)), ["Dune", "Emma"]);
    assert_eq!(files(&d.data), before);
}
