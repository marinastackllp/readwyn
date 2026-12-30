use super::*;

#[test]
fn a_file_has_one_version_until_a_change() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    let missing = version(&path).unwrap_err();
    assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    std::fs::write(&path, b"a book").unwrap();
    let first = version(&path).unwrap();
    std::fs::read(&path).unwrap();
    assert_eq!(version(&path).unwrap(), first);
    std::fs::write(&path, b"a longer book").unwrap();
    assert_ne!(version(&path).unwrap(), first);
}

#[test]
fn another_file_with_the_same_size_and_time_has_another_version() {
    let dir = tempfile::tempdir().unwrap();
    let at = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let file = |name: &str, bytes: &[u8]| {
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(at).unwrap();
        path
    };
    let path = file("book.epub", b"a book");
    let other = file("other.epub", b"A BOOK");
    let first = version(&path).unwrap();
    std::fs::rename(&other, &path).unwrap();
    assert_ne!(version(&path).unwrap(), first);
}
