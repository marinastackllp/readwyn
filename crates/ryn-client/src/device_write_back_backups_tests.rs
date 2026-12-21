//! The backups of a write-back through another Mac have the names of the backups of a
//! sync on this Mac (`<time>/`, `<time>-kindle/`), so the prune keeps only the newest
//! `KEEP_BACKUPS` of each kind (`docs/storage.md`, "kobo-backups/").

use super::*;

/// The folders of `backups` whose names end with `suffix`.
fn folders(backups: &Path, suffix: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(backups)
        .unwrap()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(suffix) && !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

#[test]
fn a_kobo_write_back_backs_up_into_a_folder_of_its_time_and_prunes() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = super::device_write_back_bounds_its_downloads_tests::kobo_copy(base.path());
    fs::create_dir_all(copy.mount.join(".kobo")).unwrap();
    fs::write(copy.mount.join(DATABASE), b"the database").unwrap();
    copy.hashes
        .insert(DATABASE.to_owned(), sha256_hex(b"the database"));
    for second in 0..25 {
        let old = copy.backups.join(format!("2020-01-01T00-00-{second:02}Z"));
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("KoboReader.sqlite"), b"an old database").unwrap();
    }
    let (wired, _asked) = super::device_write_back_bounds_its_downloads_tests::wired_naming(vec![
        DATABASE.to_owned(),
    ]);
    copy.write_back(&wired).unwrap();
    let backup = copy.backup().unwrap();
    assert_eq!(backup.file_name().unwrap(), "KoboReader.sqlite");
    assert_eq!(fs::read(&backup).unwrap(), b"the database");
    let names = folders(&copy.backups, "Z");
    assert_eq!(names.len(), ryn_device::backups::KEEP_BACKUPS);
    let own = backup
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy();
    assert!(names.contains(&own.into_owned()), "{names:?}");
}

#[test]
fn a_kindle_check_backs_up_into_a_folder_of_its_time() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Volumes").join("Kindle");
    let sidecar = "documents/Book.sdr/Book.mbp";
    fs::create_dir_all(mount.join("documents/Book.sdr")).unwrap();
    fs::write(mount.join(sidecar), b"positions").unwrap();
    fs::create_dir_all(base.path().join("app")).unwrap();
    let mut copy = DeviceCopy {
        mount,
        root: base.path().join("copies/x/Kindle"),
        hashes: [(sidecar.to_owned(), sha256_hex(b"positions"))].into(),
        server: None,
        backups: base.path().join("app/kobo-backups"),
        backup: None,
        kindle: true,
        empty: Default::default(),
        card: None,
        on_card: false,
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    };
    let changes = vec![(sidecar.to_owned(), Some(b"new positions".to_vec()))];
    copy.check_and_back_up_kindle(&changes).unwrap();
    let backup = copy.backup().unwrap();
    // The name is the time of the backup, as `2026-10-03T20-19-47Z-kindle`.
    let names = folders(&copy.backups, "-kindle");
    assert_eq!(names.len(), 1);
    let name = backup.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(names[0], name);
    assert_eq!(name.len(), "2026-10-03T20-19-47Z-kindle".len(), "{name}");
    assert_eq!(name.as_bytes()[10], b'T', "{name}");
    assert_eq!(fs::read(backup.join(sidecar)).unwrap(), b"positions");
}

/// A Kobo with a `-wal` file that is not empty: the backup holds the database and its
/// `-wal` file, as a backup of a sync on this Mac does. A database without its `-wal`
/// file does not match the device.
#[test]
fn a_kobo_write_back_backs_up_the_wal_file_too() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = super::device_write_back_bounds_its_downloads_tests::kobo_copy(base.path());
    fs::create_dir_all(copy.mount.join(".kobo")).unwrap();
    fs::write(copy.mount.join(DATABASE), b"the database").unwrap();
    fs::write(
        copy.mount.join(".kobo/KoboReader.sqlite-wal"),
        b"the frames",
    )
    .unwrap();
    copy.hashes
        .insert(DATABASE.to_owned(), sha256_hex(b"the database"));
    let (wired, _asked) = super::device_write_back_bounds_its_downloads_tests::wired_naming(vec![
        DATABASE.to_owned(),
    ]);
    copy.write_back(&wired).unwrap();
    let backup = copy.backup().unwrap();
    assert_eq!(
        fs::read(backup.with_file_name("KoboReader.sqlite-wal")).unwrap(),
        b"the frames"
    );
}
