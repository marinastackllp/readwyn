use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use super::*;

const ON_DEVICE: usize = 20_000;

const SENT: usize = 2_000;

const LIMIT: Duration = Duration::from_secs(60);

const NAME_LIMIT: usize = 64;

const LONG: &str = "Books/吾輩は猫である吾輩は猫である吾輩は猫である吾輩は猫である.kepub.epub";

fn composed(i: usize) -> String {
    format!("Caf\u{e9} {i:05}.kepub.epub")
}

fn decomposed(i: usize) -> String {
    format!("Cafe\u{301} {i:05}.kepub.epub")
}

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
    let mut sent: Vec<(usize, Vec<String>)> = (0..SENT)
        .map(|i| (i, vec![format!("Books/{}", composed(i))]))
        .collect();
    sent.push((SENT, vec![LONG.to_owned()]));
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let split =
            DeviceCopy::empty(&mount, &folder, &backups, false, NAME_LIMIT).map(|mut copy| {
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

const LEFT_OUT: usize = 10_000;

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

#[test]
fn fix_the_titles_of_many_left_out_books_come_from_one_pass_over_the_book_list() {
    const SHORT_LIMIT: usize = 16;
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    let folder = base.path().join("copies").join("one");
    let backups = base.path().join("backups");
    let books: Vec<ryn_device::DeviceBook> = (0..ON_DEVICE)
        .map(|i| listed(format!("Books/{}", composed(i)), format!("Book {i}")))
        .collect();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let settled = DeviceCopy::empty(&mount, &folder, &backups, false, SHORT_LIMIT).and_then(
            |mut copy| {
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
