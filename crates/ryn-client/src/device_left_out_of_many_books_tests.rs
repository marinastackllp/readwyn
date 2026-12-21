// Tests of the files that a device copy leaves out, for many books
// (`crates/ryn-client/src/device.rs`, `docs/security.md`, "A lookup in a list of the data
// uses a map or an index"): the check of the books of a send reads no folder of the device,
// and the titles of many left-out books come from one pass over the book list.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use super::*;

/// The book files of the device, all in one folder.
const ON_DEVICE: usize = 20_000;

/// The books of the send.
const SENT: usize = 2_000;

/// The time limit of each step in a debug build on the shared build server. A read of the
/// folder of 20,000 names for each book, or a pass over the book list for each left-out
/// book, took minutes there.
const LIMIT: Duration = Duration::from_secs(60);

/// The largest name of the copies of these tests. A test folder cannot hold a name over 255
/// bytes, so a name over this limit stands for a long name of a FAT volume.
const NAME_LIMIT: usize = 64;

/// A book file under a CJK name of 84 bytes.
const LONG: &str = "Books/吾輩は猫である吾輩は猫である吾輩は猫である吾輩は猫である.kepub.epub";

/// The name of book `i` in NFC, as the device database and the library name it.
fn composed(i: usize) -> String {
    format!("Caf\u{e9} {i:05}.kepub.epub")
}

/// The name of book `i` in NFD, as macOS writes it to the FAT volume of the device.
fn decomposed(i: usize) -> String {
    format!("Cafe\u{301} {i:05}.kepub.epub")
}

/// A send through another computer checks the recorded path of each book against the files
/// that the copy leaves out. Each check read the folders of the path before
/// (`ryn_device::files::stored_file`), so a send of many books to a large Kobo whose names
/// macOS wrote in NFD was quadratic in the number of books.
#[test]
fn fix_the_check_of_the_books_of_a_send_reads_no_folder() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Volumes").join("KOBOeReader");
    let books = mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    for i in 0..ON_DEVICE {
        fs::write(books.join(decomposed(i)), b"x").unwrap();
    }
    fs::write(mount.join(LONG), b"a book").unwrap();
    let folder = base.path().join("copies").join("one");
    let backups = base.path().join("backups");
    // Each book of the send with its recorded path; the last one is the long-named book.
    let mut sent: Vec<(usize, Vec<String>)> = (0..SENT)
        .map(|i| (i, vec![format!("Books/{}", composed(i))]))
        .collect();
    sent.push((SENT, vec![LONG.to_owned()]));
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let split =
            DeviceCopy::empty(&mount, &folder, &backups, false, NAME_LIMIT).map(|mut copy| {
                // The walk of the copy notes the long name.
                assert!(copy.leaves_out(LONG));
                copy.split_left_out(&sent)
            });
        let _ = tx.send(split.map_err(|e| e.message));
    });
    match rx.recv_timeout(LIMIT) {
        Ok(Ok((left_out, go))) => {
            assert_eq!(
                left_out,
                [SENT],
                "the long-named book stays out of the send"
            );
            assert_eq!(go, (0..SENT).collect::<Vec<_>>(), "the other books go");
        }
        Ok(Err(error)) => panic!("the copy failed: {error}"),
        Err(RecvTimeoutError::Timeout) => panic!(
            "the check of a send of {SENT} books to a Kobo of {ON_DEVICE} books named in NFD \
             did not end in {LIMIT:?}"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the check thread panicked"),
    }
}

/// The left-out books of the copy.
const LEFT_OUT: usize = 10_000;

/// A Kobo book of the book list.
fn listed(path: String, title: String) -> ryn_device::DeviceBook {
    ryn_device::DeviceBook {
        path,
        on_card: false,
        title,
        attribution: None,
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: String::new(),
    }
}

/// The copy takes the title of each left-out book from the book list of the device. It
/// scanned the whole list, with a compare in NFC of each path, for each left-out book
/// before, so a Kobo of many long names was quadratic in the number of books.
#[test]
fn fix_the_titles_of_many_left_out_books_come_from_one_pass_over_the_book_list() {
    // Each name is longer than this limit, so the copy leaves out every book.
    const SHORT_LIMIT: usize = 16;
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    let folder = base.path().join("copies").join("one");
    let backups = base.path().join("backups");
    // The book list names each file in NFC, as the database of a Kobo does.
    let books: Vec<ryn_device::DeviceBook> = (0..ON_DEVICE)
        .map(|i| listed(format!("Books/{}", composed(i)), format!("Book {i}")))
        .collect();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let settled = DeviceCopy::empty(&mount, &folder, &backups, false, SHORT_LIMIT).and_then(
            |mut copy| {
                // The walk of the copy notes the names as the volume stores them: in NFD.
                for i in 0..LEFT_OUT {
                    assert!(copy.leaves_out(&format!("Books/{}", decomposed(i))));
                }
                copy.settle_left_out(Some(&books))?;
                Ok((copy.left_out_books(), copy.left.stand_ins.len()))
            },
        );
        let _ = tx.send(settled.map_err(|e| e.message));
    });
    match rx.recv_timeout(LIMIT) {
        Ok(Ok((left_out, stand_ins))) => {
            assert_eq!(left_out.len(), LEFT_OUT, "each left-out book is named");
            for (i, (key, title)) in left_out.iter().enumerate() {
                assert_eq!(*key, format!("Books/{}", decomposed(i)));
                assert_eq!(*title, format!("Book {i}"), "the title of its row");
            }
            assert_eq!(stand_ins, 0, "the Kobo has added every book");
        }
        Ok(Err(error)) => panic!("the copy failed: {error}"),
        Err(RecvTimeoutError::Timeout) => panic!(
            "the titles of {LEFT_OUT} left-out books from a list of {ON_DEVICE} books did not \
             come in {LIMIT:?}"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the copy thread panicked"),
    }
}
