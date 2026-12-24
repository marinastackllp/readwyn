use super::*;

use std::io::Cursor;

use crate::wordnet::test_files::cat;

fn failure(code: std::os::raw::c_int) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None)
}

#[test]
fn a_build_into_a_folder_that_is_gone_says_so_and_makes_no_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gone = dir.path().join("WordNet");
    let error =
        build(&mut Cursor::new(cat()), &gone.join("wordnet.db")).expect_err("the folder is gone");
    assert_eq!(error, Fault::FolderGone.message());
    assert!(!gone.exists());
}

#[test]
fn an_index_that_another_program_holds_for_a_moment_is_replaced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("wordnet.db");
    let hold = ryn_api::fs_retry::test_holds::hold(&path, 2);
    assert_eq!(build(&mut Cursor::new(cat()), &path), Ok(1));
    assert!(hold.has_ended());
    assert!(Index::open_built(&path).expect("the index reads").is_some());
}

#[test]
fn an_error_of_sqlite_has_the_message_of_its_fault() {
    assert_eq!(
        sql(failure(rusqlite::ffi::SQLITE_FULL)),
        Fault::DiskFull.message()
    );
    assert_eq!(
        sql(failure(rusqlite::ffi::SQLITE_IOERR_WRITE)),
        Fault::DiskError.message()
    );
    assert_eq!(
        sql(failure(rusqlite::ffi::SQLITE_PERM)),
        Fault::NoAccess.message()
    );
}

#[test]
fn a_build_that_works_leaves_only_the_index() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("wordnet.db");
    assert_eq!(build(&mut Cursor::new(cat()), &path), Ok(1));
    assert!(path.is_file());
    assert_eq!(temporary_files(dir.path()), Vec::<String>::new());
    assert!(Index::open_built(&path).expect("the index reads").is_some());
}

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
