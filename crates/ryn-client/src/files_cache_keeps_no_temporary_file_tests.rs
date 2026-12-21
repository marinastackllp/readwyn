//! The file cache of the server of another Mac under a fault of the computer: a copy that
//! does not go in place leaves no temporary file, the error gives the message of the fault,
//! and the start removes what a stopped process left (`docs/storage.md`, "Temporary
//! files").

use super::*;

/// The names in `dir` that start with a dot: temporary files.
fn hidden(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with('.'))
        .collect()
}

#[test]
fn a_kept_copy_is_in_its_place_and_no_temporary_file_stays() {
    let base = tempfile::tempdir().unwrap();
    let dir = base.path().join("Remote/server/files");
    let cache = FileCache::new(dir.clone());
    let local = cache.local(Path::new("/books/cover.jpg"));

    cache.store(&local, b"cover").unwrap();

    assert_eq!(fs::read(&local).unwrap(), b"cover");
    assert_eq!(hidden(&dir), Vec::<String>::new());
    assert_eq!(hidden(local.parent().unwrap()), Vec::<String>::new());
}

#[test]
fn a_copy_that_does_not_go_in_place_leaves_no_temporary_file() {
    let base = tempfile::tempdir().unwrap();
    let dir = base.path().join("Remote/server/files");
    let cache = FileCache::new(dir.clone());
    let local = cache.local(Path::new("/books/cover.jpg"));
    // A folder that is not empty at the place of the copy: the rename fails.
    fs::create_dir_all(local.join("inside")).unwrap();

    assert!(cache.store(&local, b"cover").is_err());

    assert_eq!(hidden(&dir), Vec::<String>::new());
    assert_eq!(hidden(local.parent().unwrap()), Vec::<String>::new());
}

#[cfg(unix)]
#[test]
fn a_cache_that_takes_no_file_gives_the_message_of_the_fault() {
    use std::os::unix::fs::PermissionsExt as _;
    let base = tempfile::tempdir().unwrap();
    let dir = base.path().join("Remote/server/files");
    let cache = FileCache::new(dir.clone());
    let local = cache.local(Path::new("/books/cover.jpg"));
    fs::create_dir_all(local.parent().unwrap()).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();

    let result = cache.store(&local, b"cover");

    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    // SAFETY: geteuid has no preconditions.
    if unsafe { libc::geteuid() } == 0 {
        // The superuser writes in a folder without permission: no fault.
        ryn_test_rules::skip(
            "the test runs as the superuser, who writes in a folder without permission",
        );
        return;
    }
    assert_eq!(
        result.unwrap_err().message,
        ryn_api::fault::Fault::NoAccess.message()
    );
    assert_eq!(hidden(&dir), Vec::<String>::new());
}

#[test]
fn the_start_removes_the_temporary_files_of_a_stopped_process() {
    let base = tempfile::tempdir().unwrap();
    let remote = base.path().join("Remote");
    let dir = remote.join("server/files");
    fs::create_dir_all(&dir).unwrap();
    // A process ID above the limit of Linux and macOS: the process no longer runs.
    let stopped = dir.join(".0d34.epub.99999999-1a.tmp");
    fs::write(&stopped, b"part").unwrap();
    let own = dir.join(ryn_api::fs_temp::temporary_name("0d35.epub"));
    fs::write(&own, b"part").unwrap();

    sweep_caches(&remote);

    assert!(!stopped.exists(), "the file of a stopped process stayed");
    assert!(own.exists(), "the file of a process that runs went");
}
