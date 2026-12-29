use super::*;

/// SQLite would read the old WAL file as changes of the new database.
#[test]
fn the_new_database_comes_only_after_the_old_wal_files_went() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::write(mount.join(DATABASE), b"old database").unwrap();
    let wal = mount.join(".kobo/KoboReader.sqlite-wal");
    let shm = mount.join(".kobo/KoboReader.sqlite-shm");
    let staged = base.path().join("staged");
    fs::write(&staged, b"new database").unwrap();
    let changes = || {
        vec![
            (DATABASE.to_owned(), Some(staged.clone())),
            (".kobo/KoboReader.sqlite-shm".to_owned(), None),
            (".kobo/KoboReader.sqlite-wal".to_owned(), None),
            (".kobo/KoboReader.sqlite-journal".to_owned(), None),
        ]
    };

    // The removal of a file fails at a folder.
    fs::create_dir(&wal).unwrap();
    assert!(place_files(&mount, changes()).is_err());
    assert_eq!(fs::read(mount.join(DATABASE)).unwrap(), b"old database");

    fs::remove_dir(&wal).unwrap();
    fs::write(&wal, b"old frames").unwrap();
    fs::write(&shm, b"old index").unwrap();
    place_files(&mount, changes()).unwrap();
    assert_eq!(fs::read(mount.join(DATABASE)).unwrap(), b"new database");
    assert!(!wal.exists() && !shm.exists());
}
