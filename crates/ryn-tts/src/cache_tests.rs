use std::time::{Duration, SystemTime};

use super::*;

fn key(n: u8) -> String {
    format!("{n:02x}{}", "ab".repeat(31))
}

fn age(cache: &AudioCache, key: &str, seconds_ago: u64) {
    let path = file_of(cache.dir(), key);
    let file = fs::File::options().append(true).open(path).expect("open");
    file.set_modified(SystemTime::now() - Duration::from_secs(seconds_ago))
        .expect("time");
}

#[test]
fn a_kept_file_reads_back() {
    let dir = tempfile::tempdir().expect("dir");
    let cache = AudioCache::new(dir.path().to_path_buf(), 1000);
    assert_eq!(cache.get(&key(1)), None);
    cache.put(&key(1), b"abc").expect("put");
    assert_eq!(cache.get(&key(1)).as_deref(), Some(&b"abc"[..]));
    assert_eq!(cache.size(), 3);
    assert!(
        dir.path()
            .join("01")
            .join(format!("{}.opus", key(1)))
            .is_file()
    );
}

#[test]
fn past_the_limit_the_files_used_longest_ago_go() {
    let dir = tempfile::tempdir().expect("dir");
    let cache = AudioCache::new(dir.path().to_path_buf(), 130);
    for n in 0..4 {
        cache.put(&key(n), &[0u8; 30]).expect("put");
        age(&cache, &key(n), 100 - u64::from(n));
    }
    // A read of the oldest file makes it the newest.
    assert!(cache.get(&key(0)).is_some());
    cache.put(&key(9), &[0u8; 30]).expect("put");
    assert!(cache.size() <= 117, "{}", cache.size());
    assert!(cache.get(&key(0)).is_some());
    assert!(cache.get(&key(9)).is_some());
    assert!(cache.get(&key(1)).is_none());
    assert!(cache.get(&key(2)).is_none());
    assert!(cache.get(&key(3)).is_some());
}

#[test]
fn the_size_of_a_new_cache_counts_the_files_on_disk() {
    let dir = tempfile::tempdir().expect("dir");
    AudioCache::new(dir.path().to_path_buf(), 1000)
        .put(&key(2), &[1u8; 40])
        .expect("put");
    let again = AudioCache::new(dir.path().to_path_buf(), 1000);
    assert_eq!(again.size(), 40);
    again.put(&key(3), &[1u8; 10]).expect("put");
    assert_eq!(again.size(), 50);
    again.clear();
    assert_eq!(again.size(), 0);
    assert_eq!(folder_size(dir.path()), 0);
}

#[test]
fn an_audiobook_folder_has_no_limit() {
    let dir = tempfile::tempdir().expect("dir");
    let book = Folder::new(dir.path().join("book"));
    fs::create_dir(book.dir()).expect("folder");
    for n in 0..5 {
        book.put(&key(n), &[0u8; 100]).expect("put");
    }
    assert_eq!(book.size(), 500);
    assert!(book.has(&key(4)));
    assert_eq!(book.get(&key(4)).map(|b| b.len()), Some(100));
}
