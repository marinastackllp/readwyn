//! The removal of a copy of an e-reader that a stop interrupted: its moved folder
//! (`.removing-<pid>-…`, `ryn_server::removal::remove_later`) goes at the next copy when
//! the process of the removal no longer runs, and the removal of a process that runs keeps
//! its folder, also when the folder is old (`docs/storage.md`, "The client and the
//! server").

use super::*;
use std::time::{Duration, SystemTime};

/// Waits until `path` is gone, at most 5 s: the removal runs on a thread of its own.
fn gone(path: &Path) -> bool {
    let end = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < end {
        if !path.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

/// The ID of a process that ran and ended.
fn stopped_process() -> u32 {
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    pid
}

/// A moved copy at `copies/<name>` with one book, its folders made an hour ago: the time of
/// a copy that a long preview or a slow removal moved.
fn moved_copy(copies: &Path, name: &str) -> PathBuf {
    let folder = copies.join(name);
    fs::create_dir_all(folder.join("1-0a1b/documents")).unwrap();
    fs::write(folder.join("1-0a1b/documents/Book.mobi"), b"book").unwrap();
    let hour_ago = SystemTime::now() - Duration::from_secs(3600);
    for path in [
        folder.join("1-0a1b/documents"),
        folder.join("1-0a1b"),
        folder.clone(),
    ] {
        fs::File::open(&path)
            .unwrap()
            .set_modified(hour_ago)
            .unwrap();
    }
    folder
}

#[test]
fn a_removal_that_a_stop_interrupted_goes_at_the_next_copy() {
    let copies = tempfile::tempdir().unwrap();
    let stopped = moved_copy(
        copies.path(),
        &format!(".removing-{}-1-0a1b-00112233", stopped_process()),
    );
    let running = moved_copy(
        copies.path(),
        &format!(".removing-{}-2-0c1d-44556677", std::process::id()),
    );

    remove_stopped_copies(copies.path());

    assert!(gone(&stopped), "the folder of a stopped removal stays");
    assert!(
        running.exists(),
        "the folder of a removal that runs went away"
    );
}

#[test]
fn a_removal_names_its_process() {
    let base = tempfile::tempdir().unwrap();
    let copy = base.path().join("1-0a1b");
    fs::create_dir_all(&copy).unwrap();
    let name = ryn_server::removal::removal_name(&copy).unwrap();
    assert_eq!(
        ryn_server::removal::removal_process(&name),
        Some(std::process::id())
    );
    assert_eq!(ryn_server::removal::removal_process("1-0a1b"), None);
    assert_eq!(ryn_server::removal::removal_process(".removing-x-1"), None);
}
