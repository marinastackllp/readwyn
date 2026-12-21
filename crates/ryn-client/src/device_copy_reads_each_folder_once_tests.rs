// Tests of `DeviceCopy::copy_books` in `crates/ryn-client/src/device.rs`
// (`docs/security.md`, "A lookup in a list of the data uses a map or an index"): the copy
// finds the files of many books under the names that the device stores through one read
// of each folder.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use super::*;

/// The books of the copy, all in one folder.
const BOOKS: usize = 20_000;

/// The time limit of the copy in a debug build on the shared build server. One read of
/// the folder of 20,000 names for each book took minutes there; one read of each folder
/// takes a few seconds.
const LIMIT: Duration = Duration::from_secs(60);

/// The name of book `i` in NFC, as the device database and the library name it.
fn composed(i: usize) -> String {
    format!("Caf\u{e9} {i:05}.kepub.epub")
}

/// The name of book `i` in NFD, as macOS writes it to the FAT volume of the device.
fn decomposed(i: usize) -> String {
    format!("Cafe\u{301} {i:05}.kepub.epub")
}

/// A Kobo of many books whose files macOS named in NFD: the copy holds each file under the
/// name that the device stores, and ends in time. Each book cost a read of the whole folder
/// before (`ryn_device::files::stored_file`), so the copy of a large Kobo was quadratic in
/// the number of books.
#[test]
fn fix_the_copy_of_many_books_reads_each_folder_once() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Volumes").join("KOBOeReader");
    let books = mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    for i in 0..BOOKS {
        fs::write(books.join(decomposed(i)), b"x").unwrap();
    }
    let paths: Vec<String> = (0..BOOKS)
        .map(|i| format!("Books/{}", composed(i)))
        .collect();
    let folder = base.path().join("copies").join("one");
    let backups = base.path().join("backups");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let copied = DeviceCopy::empty(
            &mount,
            &folder,
            &backups,
            false,
            ryn_device::files::MAX_NAME_BYTES,
        )
        .and_then(|mut copy| {
            copy.copy_books(&paths)?;
            Ok(copy.hashes.keys().cloned().collect::<Vec<String>>())
        });
        let _ = tx.send(copied.map_err(|e| e.message));
    });
    match rx.recv_timeout(LIMIT) {
        Ok(Ok(copied)) => {
            assert_eq!(copied.len(), BOOKS, "each book is copied");
            let stored: std::collections::BTreeSet<String> = fs::read_dir(&books)
                .unwrap()
                .map(|e| format!("Books/{}", e.unwrap().file_name().to_string_lossy()))
                .collect();
            for path in &copied {
                assert!(
                    stored.contains(path),
                    "{path} is the name that the device stores"
                );
            }
        }
        Ok(Err(error)) => panic!("the copy failed: {error}"),
        Err(RecvTimeoutError::Timeout) => panic!(
            "the copy of {BOOKS} books whose files are named in NFD did not end in {LIMIT:?}"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the copy thread panicked"),
    }
}
