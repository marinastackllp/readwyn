//! The mark of an import in the identity file of a library: a file that does not read is
//! the error with its fault, never a library without the mark. Else the end of an import
//! keeps the mark, and the next start removes the library (`docs/storage.md`, "Faults of
//! the computer").

use ryn_host::library_file::write_library_file;

use super::*;

#[test]
fn no_identity_file_and_a_damaged_one_are_no_mark() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!import_marked(dir.path()).unwrap());
    fs::write(dir.path().join(LIBRARY_FILE), b"{ not json").unwrap();
    assert!(!import_marked(dir.path()).unwrap());
    let id = LibraryId("library".into());
    write_library_file(dir.path(), &id, true).unwrap();
    assert!(import_marked(dir.path()).unwrap());
}

/// The memory file of this process opens, and its read fails with a disk error.
#[cfg(target_os = "linux")]
#[test]
fn an_identity_file_that_does_not_read_gives_its_fault() {
    let dir = tempfile::tempdir().unwrap();
    let memory = PathBuf::from(format!("/proc/{}/mem", std::process::id()));
    std::os::unix::fs::symlink(&memory, dir.path().join(LIBRARY_FILE)).unwrap();
    let error = import_marked(dir.path()).unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::DiskError.message());
}
