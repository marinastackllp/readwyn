use std::fs;
use std::time::Duration;

use ryn_api::Timestamp;
use ryn_fixtures::kobo::write_device;
use ryn_formats::PackageDetails;
use ryn_kobo::detect;
use ryn_kobo::send::SentFiles;

const ON_DEVICE: usize = 1_000;

const CHANGED: usize = 100;

const NEW: usize = 100;

const LIMIT: Duration = Duration::from_secs(1);

fn composed(i: usize) -> String {
    format!("Caf\u{e9} {i:05}.kepub.epub")
}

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

    ryn_test_rules::cpu::within(
        LIMIT,
        &format!(
            "the send of {CHANGED} changed and {NEW} new books to a Kobo of {ON_DEVICE} books \
             named in NFD"
        ),
        move || {
            let mut sent = SentFiles::default();
            let details = PackageDetails::default();
            let changed = (0..CHANGED).map(composed);
            for name in changed.chain((0..NEW).map(new_name)) {
                let path = format!("Books/{name}");
                let written = device.send_book(
                    b"changed",
                    &path,
                    &details,
                    &backups,
                    Timestamp(0),
                    &mut sent,
                );
                assert!(matches!(written, Ok(true)), "{path}: {written:?}");
            }
        },
    );
    for i in 0..CHANGED {
        assert_eq!(fs::read(books.join(decomposed(i))).unwrap(), b"changed");
    }
    for i in 0..NEW {
        assert_eq!(fs::read(books.join(new_name(i))).unwrap(), b"changed");
    }
    assert_eq!(fs::read_dir(&books).unwrap().count(), ON_DEVICE + NEW);
}
