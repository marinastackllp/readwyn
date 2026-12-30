use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

use ryn_api::Timestamp;
use ryn_fixtures::kobo::write_device;
use ryn_formats::PackageDetails;
use ryn_kobo::send::SentFiles;
use ryn_kobo::{KoboDevice, detect};

fn composed(i: usize) -> String {
    format!("Caf\u{e9} {i:05}.kepub.epub")
}

fn decomposed(i: usize) -> String {
    format!("Cafe\u{301} {i:05}.kepub.epub")
}

fn new_name(i: usize) -> String {
    format!("Nouveau {i:05}.kepub.epub")
}

struct Device {
    kobo: KoboDevice,
    books: PathBuf,
    backups: PathBuf,
    on_device: usize,
}

fn device_with(root: PathBuf, on_device: usize) -> Device {
    let mount = root.join("KOBOeReader");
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
        for i in 0..on_device {
            let id = format!("file:///mnt/onboard/Books/{}", composed(i));
            insert
                .execute(rusqlite::params![id, format!("Caf\u{e9} {i:05}")])
                .unwrap();
            fs::write(books.join(decomposed(i)), b"x").unwrap();
        }
    }
    rows.commit().unwrap();
    drop(conn);
    Device {
        kobo: detect(&root).remove(0),
        books,
        backups: root.join("backups"),
        on_device,
    }
}

/// A tenth of the books of the device changed, and as many are new.
fn send(device: Device) -> Device {
    let mut sent = SentFiles::default();
    let details = PackageDetails::default();
    let count = device.on_device / 10;
    for name in (0..count).map(composed).chain((0..count).map(new_name)) {
        let path = format!("Books/{name}");
        let written = device.kobo.send_book(
            b"changed",
            &path,
            &details,
            &device.backups,
            Timestamp(0),
            &mut sent,
        );
        assert!(matches!(written, Ok(true)), "{path}: {written:?}");
    }
    device
}

#[test]
fn a_send_of_many_books_to_a_kobo_in_nfd_ends_in_time() {
    let root = tempfile::tempdir().unwrap();
    let device = send(device_with(root.path().join("one"), 20));
    for i in 0..2 {
        assert_eq!(
            fs::read(device.books.join(decomposed(i))).unwrap(),
            b"changed"
        );
        assert_eq!(
            fs::read(device.books.join(new_name(i))).unwrap(),
            b"changed"
        );
    }
    assert_eq!(fs::read_dir(&device.books).unwrap().count(), 22);

    // The disk of a computer can need more time for each write than the work itself, so no limit on
    // the clock tells a square from a slow disk.
    let made = Cell::new(0);
    ryn_test_rules::cpu::assert_linear(
        "the send to a Kobo whose files are named in NFD",
        250,
        |on_device| {
            made.set(made.get() + 1);
            device_with(root.path().join(made.get().to_string()), on_device)
        },
        send,
    );
}
