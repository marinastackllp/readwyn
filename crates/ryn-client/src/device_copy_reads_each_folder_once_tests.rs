use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use super::*;

const BOOKS: usize = 20_000;

/// For a debug build on the shared build server. One read of each folder takes a few seconds, one
/// read for each book took minutes.
const LIMIT: Duration = Duration::from_secs(60);

fn composed(i: usize) -> String {
    format!("Caf\u{e9} {i:05}.kepub.epub")
}

fn decomposed(i: usize) -> String {
    format!("Cafe\u{301} {i:05}.kepub.epub")
}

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
