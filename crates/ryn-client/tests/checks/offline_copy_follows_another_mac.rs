use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, ErrorKind, HighlightChange, Level, LibraryId, ReaderBook, ReadingPosition,
};
use ryn_client::Client;

use crate::one_computer::WAIT;
use crate::other_computer::highlight_with;
use crate::two_computers::{Computer, small_book};

fn two_computers() -> (Computer, Computer, LibraryId, BookId) {
    let (a, b) = (Computer::new(), Computer::new());
    let (library, book) = a.library_with(&small_book("The Long Road"));
    b.pair_with(&a, Level::Reading);
    (a, b, library, book)
}

fn place(reader: &ReaderBook, chapter: usize) -> ReadingPosition {
    ReadingPosition {
        chapter: reader.chapters[chapter].clone(),
        offset: 1,
    }
}

fn read_to(client: &Client, library: &LibraryId, book: BookId, chapter: usize) -> ReadingPosition {
    let reader = client.open_reader(library, book).unwrap();
    let place = place(&reader, chapter);
    client.set_reading_position(library, book, &place).unwrap();
    client.close_reader(library, book).unwrap();
    place
}

fn a_kept_copy_opens_at_the_new_place_after(
    look: impl Fn(&Client, &LibraryId, BookId) -> Option<f32>,
) {
    let (a, b, library, book) = two_computers();
    read_to(&a.client, &library, book, 0);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let last = read_to(&a.client, &library, book, 1);
    let percent = a.client.book(&library, book).unwrap().row.percent_read;
    assert!(percent > Some(0.0), "{percent:?}");
    assert_eq!(look(&b.client, &library, book), percent);

    a.server.release();
    let copy = b.client.open_reader(&library, book).unwrap();
    assert_eq!(copy.position, Some(last));
}

#[test]
fn a_kept_copy_opens_where_the_other_mac_stopped() {
    a_kept_copy_opens_at_the_new_place_after(|client, library, book| {
        client.book(library, book).unwrap().row.percent_read
    });
}

#[test]
fn a_kept_copy_follows_the_other_mac_also_from_the_list() {
    a_kept_copy_opens_at_the_new_place_after(|client, library, book| {
        let rows = client.list_books(library, &BookQuery::default()).unwrap();
        rows.iter().find(|row| row.id == book).unwrap().percent_read
    });
}

#[test]
fn a_kept_copy_shows_a_note_written_on_the_other_mac_after_the_keep() {
    let (a, b, library, book) = two_computers();
    let new = highlight_with(Some("First thoughts."));
    let made = a.client.create_highlight(&library, book, &new).unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let change = HighlightChange::note(Some("Second thoughts.".into())).over(new.note.as_deref());
    a.client
        .update_highlight(&library, book, &made.id, &change)
        .unwrap();
    b.client.book(&library, book).unwrap();

    a.server.release();
    b.client.open_reader(&library, book).unwrap();
    let details = b.client.book(&library, book).unwrap();
    let details = details.into_highlight(&made.id).unwrap();
    assert_eq!(details.note.as_deref(), Some("Second thoughts."));
    let page = b.client.reader_chapter(&library, book, 0).unwrap();
    let page: Vec<_> = page.highlights.iter().map(|h| h.note.as_deref()).collect();
    assert_eq!(page, [Some("Second thoughts.")]);
}

#[test]
fn a_kept_copy_is_the_file_that_the_reader_reads_also_if_the_book_has_another_epub() {
    use ryn_api::health::{AddAction, AddChoice};
    use ryn_fixtures::books::{MobiCompression, epub, mobi};
    let (a, b) = (Computer::new(), Computer::new());
    let library = a.client.create_library("Home").unwrap().id;
    let mut spec = small_book("The House");
    spec.isbn = Some("9780441013593".into());
    let write = |name: &str, bytes: Vec<u8>| {
        let file = a.paths().home.join(name);
        std::fs::write(&file, bytes).unwrap();
        file
    };
    let file = write("The House.mobi", mobi(&spec, MobiCompression::PalmDoc));
    let book = a.client.add_books(&library, &[file]).unwrap().added[0];
    a.client.convert_library(&library).unwrap();
    let file = write("The House.epub", epub(&spec));
    let report = a.client.add_books(&library, &[file]).unwrap();
    let choice = AddChoice {
        path: report.review[0].path.clone(),
        action: AddAction::AddTo { book },
    };
    a.client.add_reviewed(&library, &[choice]).unwrap();
    a.client.convert_library(&library).unwrap();

    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let read = a.client.open_reader(&library, book).unwrap();
    a.server.release();

    let copy = b.client.open_reader(&library, book).unwrap();
    assert_eq!(copy.chapters, read.chapters);
    assert_eq!(copy.chapter_lengths, read.chapter_lengths);
}

#[test]
fn a_book_is_not_kept_without_its_place_while_the_other_mac_is_away() {
    let (a, b, library, book) = two_computers();
    for on in [true, false] {
        b.client.set_available_offline(&library, book, on).unwrap();
        let kept = b.client.offline_books(&library).unwrap();
        assert_eq!(!kept.is_empty(), on, "{kept:?}");
    }

    a.server.release();
    let kept = b.client.set_available_offline(&library, book, true);
    assert_eq!(kept.unwrap_err().kind, ErrorKind::Network);
    assert!(b.client.offline_books(&library).unwrap().is_empty());
}

#[test]
fn a_kept_copy_of_a_finished_book_opens_at_its_start() {
    let (a, b, library, book) = two_computers();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    read_to(&b.client, &library, book, 1);
    b.client.record_progress(&library, book, 100.0).unwrap();
    let detail = b.client.book(&library, book).unwrap();
    assert_eq!(detail.row.percent_read, Some(100.0));

    a.server.release();
    let copy = b.client.open_reader(&library, book).unwrap();
    assert_eq!(copy.position, None);
    b.client.close_reader(&library, book).unwrap();
    let first = read_to(&b.client, &library, book, 0);
    let copy = b.client.open_reader(&library, book).unwrap();
    assert_eq!(copy.position, Some(first), "the user reads the book again");
}

#[test]
fn a_kept_copy_opens_at_its_start_after_the_list_came_before_the_close() {
    let (a, b, library, book) = two_computers();
    read_to(&a.client, &library, book, 0);
    let reader = b.client.open_reader(&library, book).unwrap();
    let deadline = Instant::now() + WAIT;
    while !has_kept_place(&b.paths().app_support.join("Offline"), book) {
        assert!(Instant::now() < deadline, "the open made no copy");
        std::thread::sleep(Duration::from_millis(5));
    }
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    b.client
        .set_reading_position(&library, book, &place(&reader, 1))
        .unwrap();
    b.client.record_progress(&library, book, 100.0).unwrap();
    let list = || {
        let rows = b.client.list_books(&library, &BookQuery::default());
        rows.unwrap()[0].percent_read
    };
    assert_eq!(list(), Some(100.0));
    b.client.close_reader(&library, book).unwrap();
    list();

    a.server.release();
    let copy = b.client.open_reader(&library, book).unwrap();
    assert_eq!(copy.position, None);
}

fn has_kept_place(offline: &Path, book: BookId) -> bool {
    let folders = |dir: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default()
    };
    let place = format!("books/{}/position.json", book.0);
    folders(offline)
        .iter()
        .flat_map(|server| folders(server))
        .any(|library| library.join(&place).is_file())
}
