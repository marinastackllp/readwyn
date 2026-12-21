//! The list of the books of a Kobo finds the file of each book through one read of each
//! folder (`ryn_device::files::FileFinder`), also when no file is at its joined path: a
//! large Kobo whose file names macOS wrote in NFD, on a file system that compares names
//! byte for byte (the copy of the device on the server of another computer, a device on
//! Linux or on Windows), does not stall the e-reader screen (`docs/security.md`, "A lookup
//! in a list of the data uses a map or an index").

#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use ryn_api::calls::*;
use support::Env;

/// The book rows of the device database, half of them on the card.
const ROWS: usize = 20_000;

/// The time limit of the list in a debug build on the shared build server. One read of
/// the folder of 10,000 names for each book took minutes there; one read of each folder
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

/// Book rows for the books `range`, on the card if `on_card`, and their files in NFD
/// under `root`.
fn books_at(
    conn: &rusqlite::Connection,
    root: &Path,
    range: std::ops::Range<usize>,
    on_card: bool,
) {
    let folder = root.join("Books");
    fs::create_dir_all(&folder).unwrap();
    let prefix = if on_card { "sd" } else { "onboard" };
    let mut insert = conn
        .prepare(
            "INSERT INTO content (ContentID, ContentType, MimeType, Title, Attribution, \
             ReadStatus, ___PercentRead, FirstTimeReading, ___UserID) \
             VALUES (?1, 6, 'application/kepub+zip', ?2, 'Someone', 0, 0, 'true', '')",
        )
        .unwrap();
    for i in range {
        let id = format!("file:///mnt/{prefix}/Books/{}", composed(i));
        insert
            .execute(rusqlite::params![id, format!("Caf\u{e9} {i:05}")])
            .unwrap();
        fs::write(folder.join(decomposed(i)), b"x").unwrap();
    }
}

#[test]
fn a_kobo_of_many_books_in_nfd_lists_each_file_in_time() {
    let (ready_tx, ready_rx) = mpsc::channel();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let env = Env::new();
        let lib = env.imported();
        ryn_fixtures::kobo::write_device(&env.kobo(), &[]);
        let card = env.paths.mount_roots[0].join("KOBO SD");
        ryn_fixtures::kobo::write_calibre_device_files(&card, "A", &[]);
        let mut conn =
            rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
        let rows = conn.transaction().unwrap();
        books_at(&rows, &env.kobo(), 0..ROWS / 2, false);
        books_at(&rows, &card, ROWS / 2..ROWS, true);
        rows.commit().unwrap();
        drop(conn);
        // A file system that finds a name in its other Unicode form (APFS) finds each
        // file at its joined path: the list then reads no folder, and the check is quick.
        let _ = ready_tx.send(());
        let _ = tx.send(env.core.device_books(&lib).map_err(|e| e.message));
    });
    ready_rx
        .recv_timeout(Duration::from_secs(600))
        .expect("the device of the test is ready");
    match rx.recv_timeout(LIMIT) {
        Ok(Ok(contents)) => {
            assert_eq!(contents.not_in_library.len(), ROWS, "each row is a book");
            for (i, book) in contents.not_in_library.iter().enumerate() {
                assert_eq!(book.on_card, i >= ROWS / 2, "{}", book.path);
                assert_eq!(book.path, format!("Books/{}", composed(i)));
                assert_eq!(book.size, Some(1), "the file of {} is found", book.path);
            }
        }
        Ok(Err(error)) => panic!("the list failed: {error}"),
        Err(RecvTimeoutError::Timeout) => panic!(
            "listing a Kobo of {ROWS} books whose files are named in NFD did not end in {LIMIT:?}"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the listing thread panicked"),
    }
}
