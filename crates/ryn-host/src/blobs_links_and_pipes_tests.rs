use super::*;

#[cfg(unix)]
fn mkfifo(path: &Path) {
    let status = std::process::Command::new("mkfifo")
        .arg(path)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn a_regular_blob_reads_and_a_missing_blob_is_an_error_of_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::fs::write(&path, b"a book").unwrap();
    assert!(check(&path).is_ok());
    assert_eq!(read(&path).unwrap(), b"a book");
    let missing = dir.path().join("missing.epub");
    assert!(check(&missing).is_ok());
    let error = read(&missing).unwrap_err();
    assert_eq!(error.kind, ryn_api::ErrorKind::Io);
}

#[cfg(unix)]
#[test]
fn a_blob_that_is_no_regular_file_is_not_read_and_does_not_wait() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    std::fs::write(at("secret.txt"), b"not a book of the library").unwrap();
    symlink("/dev/urandom", at("endless.mobi")).unwrap();
    symlink(at("secret.txt"), at("outside.epub")).unwrap();
    mkfifo(&at("pipe.epub"));
    for name in ["endless.mobi", "outside.epub", "pipe.epub"] {
        let refused = Some(text!("core-blob-not-a-file").to_owned());
        assert_eq!(check(&at(name)).err().map(|e| e.message), refused, "{name}");
        assert_eq!(read(&at(name)).err().map(|e| e.message), refused, "{name}");
    }
}
