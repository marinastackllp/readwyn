use super::fake::{SIDECAR, kindle_copy, kobo_copy, wired_naming};
use super::*;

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
    let mut copy = kobo_copy(base.path());
    fs::create_dir_all(copy.mount.join(".kobo")).unwrap();
    fs::write(copy.mount.join(DATABASE), b"the database").unwrap();
    copy.hashes
        .insert(DATABASE.to_owned(), sha256_hex(b"the database"));
    for second in 0..25 {
        let old = copy.backups.join(format!("2020-01-01T00-00-{second:02}Z"));
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("KoboReader.sqlite"), b"an old database").unwrap();
    }
    let (wired, _asked) = wired_naming(vec![DATABASE.to_owned()]);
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
    let mut copy = kindle_copy(base.path(), &[(SIDECAR, b"positions")]);
    let sidecar = copy.mount.join(SIDECAR);
    fs::create_dir_all(sidecar.parent().unwrap()).unwrap();
    fs::write(&sidecar, b"positions").unwrap();
    let changes = vec![(SIDECAR.to_owned(), Some(b"new positions".to_vec()))];
    copy.check_and_back_up_kindle(&changes).unwrap();
    let backup = copy.backup().unwrap();
    let names = folders(&copy.backups, "-kindle");
    assert_eq!(names.len(), 1);
    let name = backup.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(names[0], name);
    assert_eq!(name.len(), "2026-10-03T20-19-47Z-kindle".len(), "{name}");
    assert_eq!(name.as_bytes()[10], b'T', "{name}");
    assert_eq!(fs::read(backup.join(SIDECAR)).unwrap(), b"positions");
}

#[test]
fn a_kobo_write_back_backs_up_the_wal_file_too() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    fs::create_dir_all(copy.mount.join(".kobo")).unwrap();
    fs::write(copy.mount.join(DATABASE), b"the database").unwrap();
    fs::write(
        copy.mount.join(".kobo/KoboReader.sqlite-wal"),
        b"the frames",
    )
    .unwrap();
    copy.hashes
        .insert(DATABASE.to_owned(), sha256_hex(b"the database"));
    let (wired, _asked) = wired_naming(vec![DATABASE.to_owned()]);
    copy.write_back(&wired).unwrap();
    let backup = copy.backup().unwrap();
    assert_eq!(
        fs::read(backup.with_file_name("KoboReader.sqlite-wal")).unwrap(),
        b"the frames"
    );
}
