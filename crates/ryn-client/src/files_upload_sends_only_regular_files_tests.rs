// The test makes symbolic links and a FIFO.
#![cfg(unix)]

use super::*;

#[core::prelude::v1::test]
fn only_regular_files_inside_the_folder_go() {
    use std::os::unix::fs::symlink;

    let outside = tempfile::tempdir().unwrap();
    let secret = outside.path().join("id_rsa");
    fs::write(&secret, b"a key").unwrap();

    let library = tempfile::tempdir().unwrap();
    let root = library.path();
    let real_root = fs::canonicalize(root).unwrap();
    let book = root.join("Book.epub");
    fs::write(&book, b"a book").unwrap();
    let inner = root.join("Inner.epub");
    symlink(&book, &inner).unwrap();
    let leak = root.join("Leak.pdf");
    symlink(&secret, &leak).unwrap();
    let up = root.join("up");
    symlink(root, &up).unwrap();
    let pipe = root.join("pipe.epub");
    let name = std::ffi::CString::new(pipe.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: the name is a valid C string that lives for the call.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);

    let kind = |path: &Path| fs::symlink_metadata(path).unwrap().file_type();
    assert_eq!(
        uploaded_file(&real_root, &book, kind(&book)),
        Some(book.clone())
    );
    assert_eq!(
        uploaded_file(&real_root, &inner, kind(&inner)),
        Some(fs::canonicalize(&book).unwrap())
    );
    assert_eq!(uploaded_file(&real_root, &leak, kind(&leak)), None);
    assert_eq!(uploaded_file(&real_root, &up, kind(&up)), None);
    assert_eq!(uploaded_file(&real_root, &pipe, kind(&pipe)), None);
}
