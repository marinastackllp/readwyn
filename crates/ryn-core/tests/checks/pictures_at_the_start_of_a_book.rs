use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{
    BookId, BookRow, FileContent, FileOpening, Format, LibraryId, ReaderBook, ReadingPosition,
    ReadingStatus,
};
use ryn_fixtures::books::{BookSpec, cover_jpeg, epub};
use ryn_view::open_stores::OpenStores;
use ryn_view::opened::AttachRequest;
use ryn_view::opened::actions::{add_reader_file, attach_reader};
use ryn_view::opened::place::PlaceOfAdd;

/// Six pictures before the first text.
fn picture_book(title: &str) -> Vec<u8> {
    let text = |name| {
        vec![format!(
            "The {name} stands on the quay until the boats are home."
        )]
    };
    let mut spec = BookSpec::new(title, "Wren Aldous");
    spec.chapters = vec![text("lamp"), text("hut")];
    let picture = "<div><img src=\"../images/page.jpg\" alt=\"\"/></div>";
    spec.blocks = vec![(0, 0, picture.repeat(6))];
    let plate = cover_jpeg([200, 30, 30], [30, 30, 200]);
    spec.images = vec![("page.jpg".to_owned(), plate)];
    epub(&spec)
}

fn added(env: &Env) -> (LibraryId, BookId) {
    let lib = env.home_library();
    let book = env.add_new_file(&lib, "parade.epub", &picture_book("The Parade"));
    (lib, book)
}

fn picture(book: &ReaderBook, block: u32) -> ReadingPosition {
    ReadingPosition {
        block,
        ..ReadingPosition::new(book.chapters[0].clone(), 0)
    }
}

fn end(book: &ReaderBook) -> ReadingPosition {
    ReadingPosition::new(book.chapters[1].clone(), book.chapter_lengths[1])
}

fn read(
    env: &Env,
    lib: &LibraryId,
    book: BookId,
    to: impl Fn(&ReaderBook) -> ReadingPosition,
) -> BookRow {
    let reader = env.core.open_reader(lib, book).unwrap();
    let place = to(&reader);
    env.core.set_reading_position(lib, book, &place).unwrap();
    env.core.close_reader(lib, book).unwrap();
    env.core.book(lib, book).unwrap().row
}

#[test]
fn a_book_starts_a_read_at_its_second_picture_and_not_at_its_first() {
    let env = Env::new();
    let (lib, book) = added(&env);
    for block in [0, 1] {
        let row = read(&env, &lib, book, |reader| picture(reader, block));
        let start = (row.percent_read, row.status, row.last_read);
        assert_eq!(start, (None, None, None), "block {block}");
    }
    let row = read(&env, &lib, book, |reader| picture(reader, 2));
    assert_eq!(row.percent_read, Some(0.0));
    assert_eq!(row.status, Some(ReadingStatus::CurrentlyReading));
    assert!(row.last_read.is_some());
}

#[test]
fn a_finished_book_that_is_read_again_opens_at_its_picture() {
    let env = Env::new();
    let (lib, book) = added(&env);
    let opened = || env.core.open_position(&lib, book).unwrap();
    assert_eq!(read(&env, &lib, book, end).percent_read, Some(100.0));

    let row = read(&env, &lib, book, |reader| picture(reader, 1));
    assert_eq!(row.percent_read, Some(100.0), "opened and closed");
    assert_eq!(opened(), None);

    let row = read(&env, &lib, book, |reader| picture(reader, 3));
    assert_eq!(row.percent_read, Some(0.0));
    let place = opened().expect("a place");
    assert_eq!((place.offset, place.block), (0, 3));
}

#[test]
fn a_file_left_at_its_end_then_at_a_picture_gives_its_last_place_to_the_library() {
    for block in [0, 1, 2, 3, 6] {
        let env = Env::new();
        let lib = env.home_library();
        let path = env.file("parade.epub", &picture_book("The Parade"));
        let opening = env.core.open_file(&path, Some(&lib)).unwrap();
        let FileOpening::Outside(opened) = opening else {
            panic!("a file outside of the library");
        };
        let FileContent::Book(file) = opened.content else {
            panic!("a book");
        };
        let add = PlaceOfAdd::default();
        add.begin(true);
        let stores = OpenStores::default();
        let done = add_reader_file(&env.core, &lib, path, &stores, &add);
        let book = done.unwrap().unwrap().report.added[0];
        let close = |position: ReadingPosition| {
            let left = FileContent::Book(ReaderBook {
                position: Some(position),
                ..file.clone()
            });
            let place = add.leave(left).expect("a new place");
            place.store(&env.core).unwrap();
        };

        close(end(&file));
        close(picture(&file, block));
        let request = AttachRequest {
            library: lib.clone(),
            book,
            comic: false,
            place: add.clone(),
        };
        let answer = attach_reader(&env.core, &request).unwrap().unwrap();
        env.core.close_reader(&lib, book).unwrap();
        assert!(!answer.has_progress, "block {block}: it opens in place");

        let last = ReadingPosition::new(file.chapters[1].clone(), 20);
        close(last.clone());
        let opened = env.core.open_position(&lib, book).unwrap();
        assert_eq!(opened, Some(last), "block {block}");
    }
}

#[test]
fn a_merge_takes_the_picture_of_the_copy_that_was_read() {
    let env = Env::new();
    let (lib, kept) = added(&env);
    let other = env.add_new_file(&lib, "copy.epub", &picture_book("The Parade (1818)"));
    read(&env, &lib, kept, |reader| picture(reader, 1));
    read(&env, &lib, other, |reader| picture(reader, 4));

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    let place = env.core.open_position(&lib, kept).unwrap();
    assert_eq!(place.map(|place| place.block), Some(4));
}
