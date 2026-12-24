use super::*;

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
    fs::create_dir_all(local.join("inside")).unwrap();

    assert!(cache.store(&local, b"cover").is_err());

    assert_eq!(hidden(&dir), Vec::<String>::new());
    assert_eq!(hidden(local.parent().unwrap()), Vec::<String>::new());
}

#[test]
fn a_copy_waits_for_another_program_that_holds_the_older_copy() {
    let base = tempfile::tempdir().unwrap();
    let cache = FileCache::new(base.path().join("Remote/server/files"));
    let local = cache.local(Path::new("/books/cover.jpg"));
    cache.store(&local, b"older").unwrap();

    let held = ryn_api::fs_retry::test_holds::hold(&local, 2);
    cache.store(&local, b"cover").unwrap();

    assert!(held.has_ended(), "the copy got only one try");
    assert_eq!(fs::read(&local).unwrap(), b"cover");
}

#[test]
fn an_empty_copy_does_not_show_as_kept() {
    let base = tempfile::tempdir().unwrap();
    let cache = FileCache::new(base.path().join("Remote/server/files"));
    let server = PathBuf::from("/books/cover.jpg");
    let local = cache.local(&server);
    for (bytes, kept) in [(&b"cover"[..], Some(local.clone())), (b"", None)] {
        cache.store(&local, bytes).unwrap();
        let mut slot = Some(server.clone());
        cache.keep_local(vec![&mut slot]);
        assert_eq!(slot, kept);
    }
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
    let stopped = dir.join(".0d34.epub.99999999-1a.tmp");
    fs::write(&stopped, b"part").unwrap();
    let own = dir.join(ryn_api::fs_temp::temporary_name("0d35.epub"));
    fs::write(&own, b"part").unwrap();

    sweep_caches(&remote);

    assert!(!stopped.exists(), "the file of a stopped process stayed");
    assert!(own.exists(), "the file of a process that runs went");
}
