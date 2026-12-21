//! The write-back of a Kobo database through another Mac removes the `-wal` and `-shm`
//! files of the device before it puts the new database in place. A removal that fails
//! stops the write-back, and the device keeps its database: an old `-wal` file beside the
//! new database would put old pages of the database over the new ones at the next open
//! (`docs/engine/server.md`, "A Kobo or a Kindle on a Mac that is connected to another
//! server").

use super::*;

#[test]
fn a_failed_removal_of_the_wal_file_stops_the_write_back_before_the_database() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::write(mount.join(DATABASE), b"old database").unwrap();
    // A folder in the place of the `-wal` file: its removal as a file fails.
    fs::create_dir_all(mount.join(".kobo/KoboReader.sqlite-wal")).unwrap();
    let staged = base.path().join("staged");
    fs::write(&staged, b"new database").unwrap();
    let changes = vec![
        (DATABASE.to_owned(), Some(staged)),
        (".kobo/KoboReader.sqlite-shm".to_owned(), None),
        (".kobo/KoboReader.sqlite-wal".to_owned(), None),
    ];
    assert!(place_files(&mount, changes).is_err());
    assert_eq!(fs::read(mount.join(DATABASE)).unwrap(), b"old database");
}

#[test]
fn the_wal_files_go_before_the_new_database_comes() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::write(mount.join(DATABASE), b"old database").unwrap();
    fs::write(mount.join(".kobo/KoboReader.sqlite-wal"), b"old frames").unwrap();
    fs::write(mount.join(".kobo/KoboReader.sqlite-shm"), b"old index").unwrap();
    let staged = base.path().join("staged");
    fs::write(&staged, b"new database").unwrap();
    let changes = vec![
        (DATABASE.to_owned(), Some(staged)),
        (".kobo/KoboReader.sqlite-shm".to_owned(), None),
        (".kobo/KoboReader.sqlite-wal".to_owned(), None),
        // A removal of a file that is gone already is no error.
        (".kobo/KoboReader.sqlite-journal".to_owned(), None),
    ];
    place_files(&mount, changes).unwrap();
    assert_eq!(fs::read(mount.join(DATABASE)).unwrap(), b"new database");
    assert!(!mount.join(".kobo/KoboReader.sqlite-wal").exists());
    assert!(!mount.join(".kobo/KoboReader.sqlite-shm").exists());
}
