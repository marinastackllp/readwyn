//! The sync of the folder after the rename of a built index: if it fails, the build fails
//! with the message of the fault. The build never says that it worked when the index may
//! not be on the disk after a power loss (`docs/storage.md`, "Temporary files").

use super::*;

use std::io::Cursor;

use crate::wordnet::test_files::cat;

fn full(_: &Path) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::StorageFull, "no space"))
}

fn fine(_: &Path) -> io::Result<()> {
    Ok(())
}

#[test]
fn a_failed_sync_of_the_folder_fails_the_build_with_the_fault() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("wordnet.db");
    let error = build_with(&mut Cursor::new(cat()), &path, full).expect_err("the sync fails");
    assert_eq!(error, Fault::DiskFull.message());
    assert_eq!(temporary_files(dir.path()), Vec::<String>::new());
}

#[test]
fn a_sync_of_the_folder_that_works_gives_the_index() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("wordnet.db");
    assert_eq!(build_with(&mut Cursor::new(cat()), &path, fine), Ok(1));
    assert!(path.is_file());
}

/// The temporary files of a build in `dir` ([`ryn_api::fs_temp::temporary_name`]).
fn temporary_files(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .expect("the folder reads")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| ryn_api::fs_temp::temporary_process(name).is_some())
        .collect()
}
