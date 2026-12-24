use super::*;

fn setup(root: &Path) -> (PathBuf, PathBuf, Removal) {
    let mount = root.join("Reader");
    fs::create_dir_all(mount.join("documents/Author/Book.sdr")).unwrap();
    fs::write(mount.join("documents/Author/Book.mobi"), b"book").unwrap();
    fs::write(mount.join("documents/Author/Book.mbp"), b"state").unwrap();
    fs::write(mount.join("documents/Author/Book.sdr/x.mbs"), b"x").unwrap();
    fs::write(mount.join("documents/Other.mobi"), b"other").unwrap();
    fs::create_dir_all(root.join("app")).unwrap();
    let removal = Removal {
        book: "documents/Author/Book.mobi".into(),
        beside: vec![
            "documents/Author/Book.mbp".into(),
            "documents/Author/Book.sdr".into(),
        ],
        folders: vec!["documents/Author".into()],
    };
    (mount, root.join("app/backups"), removal)
}

fn journals(backups: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(backups) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.path().join(JOURNAL))
        .filter(|p| p.is_file())
        .collect()
}

#[test]
fn a_removal_removes_the_book_the_files_beside_it_and_its_empty_folder() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backups, removal) = setup(root.path());
    remove_files(&mount, Some(&backups), &removal).unwrap();
    assert!(!mount.join("documents/Author").exists());
    assert!(mount.join("documents/Other.mobi").is_file());
    assert!(journals(&backups).is_empty());
}

#[test]
fn a_removal_without_a_journal_removes_the_same_files() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backups, removal) = setup(root.path());
    remove_files(&mount, None, &removal).unwrap();
    assert!(!mount.join("documents/Author").exists());
    assert!(mount.join("documents/Other.mobi").is_file());
    assert!(!backups.exists());
}

#[test]
fn a_removal_that_stopped_after_the_book_finishes() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backups, removal) = setup(root.path());
    begin_removal(&mount, &backups, &removal).unwrap();
    fs::remove_file(mount.join("documents/Author/Book.mobi")).unwrap();
    assert_eq!(journals(&backups).len(), 1);
    recover(&backups, &mount).unwrap();
    assert!(!mount.join("documents/Author/Book.mbp").exists());
    assert!(!mount.join("documents/Author/Book.sdr").exists());
    assert!(!mount.join("documents/Author").exists());
    assert!(mount.join("documents/Other.mobi").is_file());
    assert!(journals(&backups).is_empty());
}

#[test]
fn a_removal_that_stopped_before_the_book_leaves_every_file() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backups, removal) = setup(root.path());
    begin_removal(&mount, &backups, &removal).unwrap();
    recover(&backups, &mount).unwrap();
    assert_eq!(read(&mount, "documents/Author/Book.mobi"), b"book");
    assert_eq!(read(&mount, "documents/Author/Book.mbp"), b"state");
    assert_eq!(read(&mount, "documents/Author/Book.sdr/x.mbs"), b"x");
    assert!(journals(&backups).is_empty());
}

#[test]
fn the_journal_of_a_removal_that_runs_stays() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backups, removal) = setup(root.path());
    begin_removal(&mount, &backups, &removal).unwrap();
    fs::remove_file(mount.join("documents/Author/Book.mobi")).unwrap();
    {
        let _write = crate::facts::begin_write(&mount);
        recover(&backups, &mount).unwrap();
        assert_eq!(read(&mount, "documents/Author/Book.mbp"), b"state");
        assert_eq!(journals(&backups).len(), 1);
    }
    recover(&backups, &mount).unwrap();
    assert!(!mount.join("documents/Author").exists());
}

#[test]
fn a_removal_of_a_path_outside_the_e_reader_removes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backups, mut removal) = setup(root.path());
    removal.beside.push("../app/precious".into());
    fs::write(root.path().join("app/precious"), b"keep").unwrap();
    assert!(remove_files(&mount, Some(&backups), &removal).is_err());
    assert_eq!(read(&mount, "documents/Author/Book.mobi"), b"book");
    assert_eq!(fs::read(root.path().join("app/precious")).unwrap(), b"keep");
    assert!(journals(&backups).is_empty());
}

#[cfg(unix)]
#[test]
fn a_link_beside_the_book_goes_without_what_it_points_at() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backups, removal) = setup(root.path());
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("keep"), b"keep").unwrap();
    fs::remove_dir_all(mount.join("documents/Author/Book.sdr")).unwrap();
    std::os::unix::fs::symlink(&outside, mount.join("documents/Author/Book.sdr")).unwrap();
    remove_files(&mount, Some(&backups), &removal).unwrap();
    assert!(fs::symlink_metadata(mount.join("documents/Author/Book.sdr")).is_err());
    assert_eq!(fs::read(outside.join("keep")).unwrap(), b"keep");
}

#[test]
fn the_journal_of_a_removal_reads_back_as_it_was_written() {
    let (_, _, removal) = setup(tempfile::tempdir().unwrap().path());
    let journal = Journal {
        process: 42,
        device: None,
        mount: "/Volumes/Kindle".into(),
        files: Vec::new(),
        removal: Some(removal),
        held: BTreeMap::from([("documents/Author/Book.mbp".into(), digest_of(b"state"))]),
    };
    assert_eq!(Journal::parse(&journal.to_bytes().unwrap()), Some(journal));
}

fn read(mount: &Path, path: &str) -> Vec<u8> {
    fs::read(mount.join(path)).unwrap()
}

fn leave(mount: &Path) -> PathBuf {
    let away = mount.with_file_name("away");
    fs::rename(mount, &away).unwrap();
    away
}

#[test]
fn a_removal_finishes_when_the_e_reader_is_back() {
    for bare_folder in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (mount, backups, removal) = setup(root.path());
        begin_removal(&mount, &backups, &removal).unwrap();
        fs::remove_file(mount.join("documents/Author/Book.mobi")).unwrap();
        let away = leave(&mount);
        if bare_folder {
            fs::create_dir(&mount).unwrap();
        }
        let _ = recover(&backups, &mount);
        assert_eq!(journals(&backups).len(), 1, "bare folder: {bare_folder}");
        if bare_folder {
            fs::remove_dir(&mount).unwrap();
        }
        fs::rename(&away, &mount).unwrap();
        recover(&backups, &mount).unwrap();
        assert!(!mount.join("documents/Author").exists());
        assert!(journals(&backups).is_empty());
    }
}

#[test]
fn an_e_reader_that_leaves_before_the_last_file_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    let (mount, _, removal) = setup(root.path());
    fs::remove_file(mount.join("documents/Author/Book.mobi")).unwrap();
    leave(&mount);
    let error = removal.remove_rest(&mount, None).unwrap_err();
    assert_eq!(error.fault(), Some(Fault::DeviceGone));
}

#[test]
fn a_removal_waits_for_another_program_that_holds_a_file() {
    use ryn_api::fs_retry::test_holds::hold;
    for stopped in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (mount, backups, removal) = setup(root.path());
        let mut paths = vec![
            "documents/Author/Book.mbp",
            "documents/Author/Book.sdr",
            "documents/Author",
        ];
        if stopped {
            begin_removal(&mount, &backups, &removal).unwrap();
            fs::remove_file(mount.join(&removal.book)).unwrap();
        } else {
            paths.push(&removal.book);
        }
        let holds: Vec<_> = paths.iter().map(|p| hold(&mount.join(p), 2)).collect();
        if stopped {
            recover(&backups, &mount).unwrap();
        } else {
            remove_files(&mount, Some(&backups), &removal).unwrap();
        }
        assert!(
            holds.iter().all(|h| h.has_ended()),
            "a removal that stopped: {stopped}"
        );
        assert!(!mount.join("documents/Author").exists());
    }
}
