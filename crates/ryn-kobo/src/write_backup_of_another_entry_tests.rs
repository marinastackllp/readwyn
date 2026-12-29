use super::*;

#[test]
fn a_file_that_grew_after_its_check_is_too_large_and_leaves_no_backup() {
    let base = tempfile::tempdir().unwrap();
    let from = base.path().join("KoboReader.sqlite");
    let to = base.path().join("backup.sqlite");
    let error = copy_durably_from(&b"12345"[..], &from, &to, 4).unwrap_err();
    assert_eq!(error.to_string(), too_large(&from, 4).to_string());
    assert!(!to.exists());
    copy_durably_from(&b"1234"[..], &from, &to, 4).unwrap();
    assert_eq!(fs::read(&to).unwrap(), b"1234");
}

#[test]
fn a_backup_that_fails_after_its_first_file_leaves_no_folder() {
    let base = tempfile::tempdir().unwrap();
    let database = base.path().join("KoboReader.sqlite");
    fs::write(&database, b"the database").unwrap();
    let folder = base.path().join("backups/2026-11-26");
    fs::create_dir_all(&folder).unwrap();
    let files = vec![
        (database.clone(), folder.join("KoboReader.sqlite")),
        (
            base.path().join("KoboReader.sqlite-wal"),
            folder.join("KoboReader.sqlite-wal"),
        ),
    ];
    assert!(copy_backup(&folder, &files).is_err());
    assert!(!folder.exists(), "a backup without its -wal file stayed");
}

#[test]
fn a_failed_backup_removes_only_its_staging_folder() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("kobo-backups");
    let at = Timestamp(1_795_000_000_000);
    let first = ryn_device::backups::new_staging_folder(&root).unwrap();
    fs::write(first.join("KoboReader.sqlite"), b"the first backup").unwrap();
    let first = ryn_device::backups::publish_backup(&root, &first, at, "").unwrap();
    let second = ryn_device::backups::new_staging_folder(&root).unwrap();
    let files = vec![(
        base.path().join("missing.sqlite"),
        second.join("KoboReader.sqlite"),
    )];
    assert!(copy_backup(&second, &files).is_err());
    assert!(!second.exists());
    let names: Vec<_> = fs::read_dir(&root).unwrap().flatten().collect();
    assert_eq!(names.len(), 1, "{names:?}");
    assert_eq!(
        fs::read(first.join("KoboReader.sqlite")).unwrap(),
        b"the first backup"
    );
}

type Entry = (&'static str, fn(&Path));

fn put_folder(path: &Path) {
    fs::create_dir_all(path).unwrap();
}

#[cfg(unix)]
fn put_link(path: &Path) {
    let target = path.with_file_name("a file of the Mac");
    fs::write(&target, b"private").unwrap();
    std::os::unix::fs::symlink(&target, path).unwrap();
}

#[cfg(unix)]
fn put_pipe(path: &Path) {
    let name = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: `name` is a path that ends with a zero byte.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
}

#[test]
fn sec_an_entry_that_is_no_file_gives_the_message_of_the_check_and_no_backup() {
    let entries: &[Entry] = &[
        ("folder", put_folder),
        #[cfg(unix)]
        ("link", put_link),
        #[cfg(unix)]
        ("pipe", put_pipe),
    ];
    for (entry, put) in entries {
        let base = tempfile::tempdir().unwrap();
        let from = base.path().join("KoboReader.sqlite");
        put(&from);
        let to = base.path().join("backup.sqlite");
        let expected = text!("kobo-not-a-file-write", path = from.display().to_string());
        let (send, receive) = std::sync::mpsc::channel();
        let (source, target) = (from.clone(), to.clone());
        std::thread::spawn(move || send.send(copy_durably(&source, &target)));
        let copied = receive
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| panic!("the copy of a {entry} waits without an end"));
        for error in [copied.unwrap_err(), check_backup_file(&from).unwrap_err()] {
            assert!(
                matches!(&error, KoboError::Invalid(message) if *message == expected),
                "{entry}: {error}"
            );
        }
        assert!(!to.exists(), "{entry}");
    }
}
