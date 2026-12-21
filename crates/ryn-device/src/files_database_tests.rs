use super::*;

#[test]
fn a_missing_database_is_none_and_a_regular_one_is_its_path() {
    let root = tempfile::tempdir().unwrap();
    assert!(matches!(
        database_file(root.path(), "system/vocab.db"),
        Ok(None)
    ));
    fs::create_dir_all(root.path().join("system")).unwrap();
    fs::write(root.path().join("system/vocab.db"), b"SQLite").unwrap();
    fs::write(root.path().join("system/vocab.db-wal"), b"").unwrap();
    assert_eq!(
        database_file(root.path(), "system/vocab.db").unwrap(),
        Some(root.path().join("system/vocab.db"))
    );
    assert!(database_file(root.path(), "../vocab.db").is_err());
}

#[cfg(unix)]
#[test]
fn a_database_through_a_link_or_with_a_linked_wal_file_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("vocab.db"), b"SQLite").unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    // The database itself is a link.
    let database = mount.join("system/vocabulary/vocab.db");
    std::os::unix::fs::symlink(outside.join("vocab.db"), &database).unwrap();
    assert!(database_file(&mount, "system/vocabulary/vocab.db").is_err());
    // A folder of the path is a link.
    fs::remove_file(mount.join("system/vocabulary/vocab.db")).unwrap();
    fs::remove_dir(mount.join("system/vocabulary")).unwrap();
    std::os::unix::fs::symlink(&outside, mount.join("system/vocabulary")).unwrap();
    assert!(database_file(&mount, "system/vocabulary/vocab.db").is_err());
    // The `-wal` file is a link.
    fs::remove_file(mount.join("system/vocabulary")).unwrap();
    fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    fs::write(mount.join("system/vocabulary/vocab.db"), b"SQLite").unwrap();
    let wal = mount.join("system/vocabulary/vocab.db-wal");
    std::os::unix::fs::symlink(outside.join("vocab.db"), &wal).unwrap();
    assert!(database_file(&mount, "system/vocabulary/vocab.db").is_err());
}
