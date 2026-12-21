//! The catalogue serves a cover, a thumbnail, or a book file only if it is a regular file
//! (`docs/security.md`, "Local storage"): a library folder that another device wrote can
//! hold a symbolic link, a named pipe, or a folder under the name of a blob.

use super::*;

#[test]
fn a_regular_file_is_served_with_its_length() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cover.jpg");
    std::fs::write(&path, b"12345").unwrap();
    let (_, length) = open_regular(&path).unwrap().unwrap();
    assert_eq!(length, 5);
    assert!(
        open_regular(&dir.path().join("missing.jpg"))
            .unwrap()
            .is_none()
    );
    assert!(open_regular(dir.path()).unwrap().is_none());
}

#[cfg(unix)]
#[test]
fn sec_a_link_or_a_pipe_under_the_name_of_a_blob_is_not_served() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside.txt");
    std::fs::write(&outside, b"secret").unwrap();
    let link = dir.path().join("cover.jpg");
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    assert!(open_regular(&link).unwrap().is_none());
    let zero = dir.path().join("book.epub");
    std::os::unix::fs::symlink("/dev/zero", &zero).unwrap();
    assert!(open_regular(&zero).unwrap().is_none());
    let pipe = dir.path().join("thumb.jpg");
    let name = std::ffi::CString::new(pipe.to_str().unwrap()).unwrap();
    // SAFETY: `name` is a valid C string that lives for the call.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    // The open does not wait for a writer: the test ends.
    assert!(open_regular(&pipe).unwrap().is_none());
}
