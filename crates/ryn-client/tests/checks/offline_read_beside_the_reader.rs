//! `Client::reader_book` reads a book without a reader: the store of an added book and
//! `readwyn-cli` use it.

use ryn_api::calls::*;
use ryn_api::{BookId, Level, LibraryId, ReadingPosition};

use crate::other_computer::highlight_with;
use crate::two_computers::{Computer, is_connected, small_book};

struct Books {
    a: Computer,
    b: Computer,
    library: LibraryId,
    read: BookId,
    beside: BookId,
}

impl Books {
    fn kept() -> Books {
        let (a, b) = (Computer::new(), Computer::new());
        let (library, read) = a.library_with(&small_book("The Long Road"));
        let beside = a.add(&library, &small_book("The Short Road"));
        b.pair_with(&a, Level::Reading);
        for book in [read, beside] {
            b.client
                .set_available_offline(&library, book, true)
                .unwrap();
        }
        Books {
            a,
            b,
            library,
            read,
            beside,
        }
    }
}

#[test]
fn a_read_of_another_book_leaves_the_offline_copy_of_the_reader_open() {
    let books = Books::kept();
    let (client, library) = (&books.b.client, &books.library);
    let _away = books.a.go_away();
    client.open_reader(library, books.read).unwrap();

    let beside = client.reader_book(library, books.beside).unwrap();

    assert_eq!(beside.title, "The Short Road");
    client
        .create_highlight(library, books.read, &highlight_with(None))
        .unwrap();
    let chapter = client.reader_chapter(library, books.read, 0).unwrap();
    assert_eq!(chapter.highlights.len(), 1);
}

#[test]
fn a_book_that_was_read_without_a_reader_opens_from_its_library_again() {
    let books = Books::kept();
    let (client, library) = (&books.b.client, &books.library);
    let away = books.a.go_away();
    client.reader_book(library, books.beside).unwrap();
    client.reader_chapter(library, books.beside, 0).unwrap();
    let again = away.come_back();
    assert!(is_connected(client));

    let reader = client.open_reader(library, books.beside).unwrap();
    let turned = ReadingPosition {
        chapter: reader.chapters[1].clone(),
        offset: 1,
    };
    client
        .set_reading_position(library, books.beside, &turned)
        .unwrap();

    assert_eq!(books.b.queue_for(&books.a), []);
    let place = again.core().open_position(library, books.beside).unwrap();
    assert_eq!(place, Some(turned));
}

#[test]
fn a_book_that_is_read_without_a_reader_gives_its_matches_and_takes_a_highlight() {
    let books = Books::kept();
    let (client, library) = (&books.b.client, &books.library);
    let _away = books.a.go_away();
    client.reader_book(library, books.beside).unwrap();

    let found = client
        .search_book(library, books.beside, "Paragraph 2")
        .unwrap();
    assert_eq!(found.matches.len(), 2);
    let contexts = client.match_contexts(library, books.beside, &found.matches);
    assert_eq!(contexts.unwrap().len(), 2);
    client
        .create_highlight(library, books.beside, &highlight_with(None))
        .unwrap();
}
