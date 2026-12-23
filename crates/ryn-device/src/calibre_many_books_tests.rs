//! The match of device books to library books stays linear in the size of both lists: a
//! device database that lists very many books does not stall the e-reader screen or the
//! sync (`docs/security.md`, "A lookup in a list of the data uses a map or an index").

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use super::*;

/// The books that the device database lists (a Kobo's `content` rows or a Kindle's
/// files). Not one of them is in the library.
const DEVICE_BOOKS: usize = 50_000;

/// The books of the library.
const LIBRARY_BOOKS: usize = 5_000;

fn device_book(i: usize) -> DeviceBook {
    DeviceBook {
        path: format!("Books/Device book {i}.epub"),
        on_card: false,
        title: format!("Device book {i}"),
        attribution: Some("Someone Else".to_owned()),
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: format!("file:///mnt/onboard/Books/Device book {i}.epub"),
    }
}

fn library_book(i: usize) -> LibraryBook {
    LibraryBook {
        id: BookId(i as u64 + 1),
        title: format!("Library book {i}"),
        authors: vec!["A. Writer".to_owned()],
        device_path: None,
        calibre_uuid: None,
    }
}

#[test]
fn matching_many_device_books_to_a_large_library_ends_in_time() {
    let device: Vec<DeviceBook> = (0..DEVICE_BOOKS).map(device_book).collect();
    let library: Vec<LibraryBook> = (0..LIBRARY_BOOKS).map(library_book).collect();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(match_books(&device, &library, &[]).len());
    });
    match rx.recv_timeout(Duration::from_secs(20)) {
        Ok(matched) => assert_eq!(matched, 0, "no device book is in the library"),
        Err(RecvTimeoutError::Timeout) => panic!(
            "matching {DEVICE_BOOKS} device books to a library of {LIBRARY_BOOKS} books did \
             not end in 20 s"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the matching thread panicked"),
    }
}

/// The indexes keep the rules of the search: the first library book in library order
/// wins, for the recorded path, the calibre `uuid`, and the title.
#[test]
fn the_first_library_book_of_each_rule_wins() {
    let mut first = library_book(0);
    first.title = "Dune".into();
    first.device_path = Some("Books/dune.epub".into());
    first.calibre_uuid = Some("u-1".into());
    let mut second = library_book(1);
    second.title = "Dune".into();
    second.device_path = Some("Books/dune.epub".into());
    second.calibre_uuid = Some("u-1".into());
    let library = [first, second];

    let mut by_path = device_book(0);
    by_path.path = "Books/dune.epub".into();
    let mut by_uuid = device_book(1);
    by_uuid.path = "Books/other.epub".into();
    let mut by_title = device_book(2);
    by_title.title = "DUNE".into();
    by_title.attribution = None;
    let calibre = [
        CalibreEntry {
            lpath: "Books/other.epub".into(),
            on_card: false,
            uuid: Some("u-1".into()),
            application_id: None,
            title: "Dune".into(),
            authors: None,
        },
        CalibreEntry {
            lpath: "Books/other.epub".into(),
            on_card: false,
            uuid: Some("u-2".into()),
            application_id: None,
            title: "Dune".into(),
            authors: None,
        },
    ];
    let device = [by_path, by_uuid, by_title];
    let matched: Vec<BookId> = match_books(&device, &library, &calibre)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    // Two library books of the title "Dune" and no attribution: no match by the title.
    assert_eq!(matched, [BookId(1), BookId(1)]);
}
