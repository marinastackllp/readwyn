//! A large folder leaves its path at once, and its files go on a thread of their own
//! (`docs/security.md`). The removal of the device copy of a Kindle of 100,000 books took
//! 7 s on each side of a call of another Mac.

use super::*;
use std::path::PathBuf;

fn folder_of(files: usize) -> (tempfile::TempDir, PathBuf) {
    let base = tempfile::tempdir().unwrap();
    let folder = base.path().join("copy");
    fs::create_dir_all(folder.join("documents")).unwrap();
    for i in 0..files {
        fs::write(folder.join("documents").join(format!("Book {i}.txt")), b"").unwrap();
    }
    (base, folder)
}

#[test]
fn sec_a_folder_leaves_its_path_at_once_and_its_files_go_later() {
    let (base, folder) = folder_of(2_000);
    remove_later(&folder);
    assert!(!folder.exists());
    // The thread removes the moved folder: nothing stays in the parent.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while fs::read_dir(base.path()).unwrap().next().is_some() {
        assert!(
            std::time::Instant::now() < deadline,
            "the moved folder stayed"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[test]
fn a_missing_folder_is_no_error() {
    let base = tempfile::tempdir().unwrap();
    remove_later(&base.path().join("nothing"));
    assert_eq!(fs::read_dir(base.path()).unwrap().count(), 0);
}

#[test]
fn sec_the_call_does_not_wait_for_the_files() {
    let (_base, plain) = folder_of(20_000);
    let start = std::time::Instant::now();
    fs::remove_dir_all(&plain).unwrap();
    let direct = start.elapsed();
    let (_base, folder) = folder_of(20_000);
    let start = std::time::Instant::now();
    remove_later(&folder);
    let later = start.elapsed();
    assert!(
        later * 10 < direct,
        "remove_later took {later:?}, a direct removal {direct:?}"
    );
}
