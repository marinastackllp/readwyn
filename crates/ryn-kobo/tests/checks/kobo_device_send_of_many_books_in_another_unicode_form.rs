//! A send of many books to a large Kobo reads each folder of the device at most once and
//! lists the books of the device at most once (`SentFiles`, `docs/security.md`, "A lookup
//! in a list of the data uses a map or an index"): the file names that macOS wrote in NFD,
//! on a file system that compares names byte for byte (the copy of the device on the server
//! of another computer, a Kobo on Linux or on Windows), do not make the send quadratic in
//! the number of books.

use std::fs;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use ryn_api::Timestamp;
use ryn_fixtures::kobo::write_device;
use ryn_formats::PackageDetails;
use ryn_kobo::detect;
use ryn_kobo::send::SentFiles;

/// The books on the device, with a row and a file named in NFD.
const ON_DEVICE: usize = 20_000;

/// The books of the send that are on the device already, with another content.
const CHANGED: usize = 1_000;

/// The books of the send that are not on the device.
const NEW: usize = 1_000;

/// The time limit of the send in a debug build on the shared build server. A read of the
/// folder of 20,000 names and a list of the device for each book took far longer there.
const LIMIT: Duration = Duration::from_secs(60);

/// The name of book `i` in NFC, as the device database and the library name it.
fn composed(i: usize) -> String {
    format!("Caf\u{e9} {i:05}.kepub.epub")
}

/// The name of book `i` in NFD, as macOS writes it to the FAT volume of the device.
fn decomposed(i: usize) -> String {
    format!("Cafe\u{301} {i:05}.kepub.epub")
}

fn new_name(i: usize) -> String {
    format!("Nouveau {i:05}.kepub.epub")
}

#[test]
fn a_send_of_many_books_to_a_kobo_in_nfd_ends_in_time() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[]);
    let books = mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    let mut conn = rusqlite::Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap();
    let rows = conn.transaction().unwrap();
    {
        let mut insert = rows
            .prepare(
                "INSERT INTO content (ContentID, ContentType, MimeType, Title, Attribution, \
                 ReadStatus, ___PercentRead, FirstTimeReading, ___UserID) \
                 VALUES (?1, 6, 'application/kepub+zip', ?2, 'Someone', 0, 0, 'true', '')",
            )
            .unwrap();
        for i in 0..ON_DEVICE {
            let id = format!("file:///mnt/onboard/Books/{}", composed(i));
            insert
                .execute(rusqlite::params![id, format!("Caf\u{e9} {i:05}")])
                .unwrap();
            fs::write(books.join(decomposed(i)), b"x").unwrap();
        }
    }
    rows.commit().unwrap();
    drop(conn);
    let device = detect(root.path()).remove(0);
    let backups = root.path().join("backups");

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut sent = SentFiles::default();
        let details = PackageDetails::default();
        let mut result = Ok(());
        for i in 0..CHANGED.max(NEW) {
            for path in [
                (i < CHANGED).then(|| format!("Books/{}", composed(i))),
                (i < NEW).then(|| format!("Books/{}", new_name(i))),
            ]
            .into_iter()
            .flatten()
            {
                let written = device.send_book(
                    b"changed",
                    &path,
                    &details,
                    &backups,
                    Timestamp(0),
                    &mut sent,
                );
                if !matches!(written, Ok(true)) {
                    result = Err(format!("{path}: {written:?}"));
                }
            }
        }
        let _ = tx.send(result);
    });
    match rx.recv_timeout(LIMIT) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => panic!("the send failed: {error}"),
        Err(RecvTimeoutError::Timeout) => panic!(
            "the send of {CHANGED} changed and {NEW} new books to a Kobo of {ON_DEVICE} books \
             named in NFD did not end in {LIMIT:?}"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the send thread panicked"),
    }
    // Each changed book replaced the file that the volume stores, and no second file in NFC
    // came beside it.
    for i in 0..CHANGED {
        assert_eq!(fs::read(books.join(decomposed(i))).unwrap(), b"changed");
    }
    for i in 0..NEW {
        assert_eq!(fs::read(books.join(new_name(i))).unwrap(), b"changed");
    }
    assert_eq!(fs::read_dir(&books).unwrap().count(), ON_DEVICE + NEW);
}
