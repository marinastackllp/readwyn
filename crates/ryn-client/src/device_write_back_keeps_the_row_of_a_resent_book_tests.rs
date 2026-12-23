//! The write-back of a resent book through another Mac. The Kobo adds a book again, as a new
//! book without its reading state, its highlights, and its collections, if the size of the
//! file differs from `___FileSize` of its row, and it compares no size of 0
//! (`ryn_kobo::send`). So a write-back that stops at any file leaves each row with the size
//! of the file on the Kobo, or with no size.

use super::device_write_back_bounds_its_downloads_tests::{kobo_copy, wired_holding};
use super::*;
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_fixtures::sqlite;

const OLD: &[u8] = b"the old file";
const NEW: &[u8] = b"the new file with the new details";

fn set_file_size(database: &Path, content_id: &str, size: usize) {
    sqlite::execute(
        database,
        &format!("UPDATE content SET ___FileSize = {size} WHERE ContentID = '{content_id}'"),
    );
}

fn file_size(database: &Path, content_id: &str) -> i64 {
    sqlite::integer(
        database,
        &format!("SELECT ___FileSize FROM content WHERE ContentID = '{content_id}'"),
    )
}

/// A Kobo with a card, and the server that sent its books again: each book has a new file,
/// and the database of the server has its new size.
struct Resend {
    base: tempfile::TempDir,
    copy: DeviceCopy,
    /// The book files on the Kobo and on its card, each with its `ContentID`.
    books: Vec<(PathBuf, String)>,
    new_database: Vec<u8>,
    files: Vec<(PathBuf, String, Vec<u8>)>,
}

impl Resend {
    fn new() -> Resend {
        let base = tempfile::tempdir().unwrap();
        let mut copy = kobo_copy(&base.path().join("device"));
        let mut card = kobo_copy(&base.path().join("card"));
        card.on_card = true;
        card.server = Some(PathBuf::from("/server/uploads/card"));
        let on_card = |mut book: KoboBook| {
            book.on_card = true;
            book
        };
        let books = [
            KoboBook::new("Books/A - Dune.kepub.epub", "Dune", "A"),
            KoboBook::new("Books/Z - Emma.kepub.epub", "Emma", "Z"),
            on_card(KoboBook::new("Books/C - Card.kepub.epub", "Card", "C")),
        ];
        write_device(&copy.mount, &books);
        let new_database = base.path().join("new.sqlite");
        let database = copy.mount.join(DATABASE);
        let mut places = Vec::new();
        let mut files = Vec::new();
        for book in &books {
            let volume = if book.on_card { &card } else { &copy };
            let file = volume.mount.join(&book.path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, OLD).unwrap();
            set_file_size(&database, &book.content_id(), OLD.len());
            places.push((file, book.content_id()));
            files.push((
                volume.server.clone().unwrap(),
                book.path.clone(),
                NEW.to_vec(),
            ));
        }
        fs::copy(&database, &new_database).unwrap();
        for book in &books {
            set_file_size(&new_database, &book.content_id(), NEW.len());
        }
        let new_database = fs::read(new_database).unwrap();
        files.push((
            copy.server.clone().unwrap(),
            DATABASE.to_owned(),
            new_database.clone(),
        ));
        copy.hashes.insert(
            DATABASE.to_owned(),
            sha256_hex(&fs::read(&database).unwrap()),
        );
        copy.card = Some(Box::new(card));
        Resend {
            base,
            copy,
            books: places,
            new_database,
            files,
        }
    }

    /// The write-back stops at a new file in the folder `folder` of the volume at `server`:
    /// a file has the name of the folder.
    fn stops_at(&mut self, on_card: bool, folder: &str) {
        let volume = if on_card {
            self.copy.card.as_deref().unwrap()
        } else {
            &self.copy
        };
        fs::write(volume.mount.join(folder), b"no folder").unwrap();
        self.files.push((
            volume.server.clone().unwrap(),
            format!("{folder}/New.epub"),
            NEW.to_vec(),
        ));
    }

    /// The write-back fails. It gives the count of the books with their new file.
    fn fails(&mut self) -> usize {
        let wired = wired_holding(self.files.clone());
        self.copy.write_back(&wired).unwrap_err();
        let database = self.copy.mount.join(DATABASE);
        let mut new = 0;
        for (file, content_id) in &self.books {
            let bytes = fs::read(file).unwrap();
            assert!(bytes == OLD || bytes == NEW, "{content_id} is not whole");
            new += usize::from(bytes == NEW);
            let size = file_size(&database, content_id);
            assert!(
                size == 0 || size == bytes.len() as i64,
                "the Kobo adds {content_id} again as a new book: its row has the size {size}, \
                 and its file has {} bytes",
                bytes.len()
            );
        }
        new
    }
}

#[test]
fn a_write_back_that_stops_before_the_books_keeps_their_rows() {
    let mut resend = Resend::new();
    resend.stops_at(false, "A");
    resend.fails();
}

#[test]
fn a_write_back_that_stops_between_two_books_keeps_their_rows() {
    let mut resend = Resend::new();
    resend.stops_at(false, "Books/M");
    assert!(resend.fails() > 0, "precondition: a book came");
}

#[test]
fn a_write_back_that_stops_at_the_card_keeps_the_rows_of_its_books() {
    let mut resend = Resend::new();
    resend.stops_at(true, "A");
    resend.fails();
}

/// The whole write-back puts the database of the server on the Kobo, byte for byte, with
/// each new file, and leaves nothing in the app folder.
#[test]
fn a_whole_write_back_gives_each_row_the_size_of_its_new_file() {
    let mut resend = Resend::new();
    let wired = wired_holding(resend.files.clone());
    resend.copy.write_back(&wired).unwrap();
    for (file, _) in &resend.books {
        assert_eq!(fs::read(file).unwrap(), NEW);
    }
    let database = resend.copy.mount.join(DATABASE);
    assert_eq!(fs::read(&database).unwrap(), resend.new_database);
    let left = fs::read_dir(staging_root(&resend.copy.backups)).unwrap();
    assert_eq!(left.count(), 0, "{}", resend.base.path().display());
}
