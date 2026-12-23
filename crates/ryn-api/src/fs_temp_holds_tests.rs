use super::*;

#[test]
fn a_file_holds_only_its_own_whole_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file");
    assert!(!holds(&path, b"content"), "no file");
    fs::write(&path, b"content").unwrap();
    assert!(holds(&path, b"content"));
    assert!(!holds(&path, b"conten"));
    assert!(!holds(&path, b"content and more"));
    assert!(!holds(&path, b"c0ntent"));
    assert!(!holds(dir.path(), b""), "a folder");
}

#[cfg(unix)]
#[test]
fn a_link_holds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file");
    fs::write(&path, b"content").unwrap();
    let link = dir.path().join("link");
    std::os::unix::fs::symlink(&path, &link).unwrap();
    assert!(!holds(&link, b"content"));
}
