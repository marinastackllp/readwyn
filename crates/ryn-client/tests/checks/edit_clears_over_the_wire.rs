use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId, BooksEdit, LibraryId, SeriesRef};
use ryn_client::Wired;
use ryn_server::{Server, ServerConfig};

use crate::one_computer::Home;

struct Shared {
    _home: Arc<Home>,
    server: Arc<Server>,
    socket: Arc<Wired>,
    library: LibraryId,
    book: BookId,
}

fn a_book_with_details() -> Shared {
    let home = Home::new(&ServerConfig {
        port: 0,
        ..ServerConfig::default()
    });
    let server = home.server();
    let core = server.core();
    let library = core.create_library("Mine").unwrap().id;
    let file = home.paths.home.join("emma.epub");
    let spec = ryn_fixtures::books::BookSpec::new("Emma", "Jane Austen");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let book = core.add_books(&library, &[file]).unwrap().added[0];
    let set = BookEdit {
        series: Some(Some(SeriesRef {
            name: "Austen novels".into(),
            index: 4.0,
        })),
        publisher: Some(Some("John Murray".into())),
        description: Some(Some("A novel.".into())),
        ..BookEdit::default()
    };
    core.edit_details(&library, book, &set).unwrap();
    let detail = core.book(&library, book).unwrap();
    assert!(detail.row.series.is_some() && detail.publisher.is_some());
    assert!(detail.description.is_some());
    let socket = ryn_client::running_server(core, &home.identity(core)).expect("the Unix socket");
    Shared {
        _home: home,
        server,
        socket,
        library,
        book,
    }
}

#[test]
fn clearing_fields_in_edit_details_survives_the_socket() {
    let shared = a_book_with_details();
    let clear = BookEdit {
        series: Some(None),
        publisher: Some(None),
        description: Some(None),
        ..BookEdit::default()
    };
    let (library, book) = (&shared.library, shared.book);
    shared.socket.edit_details(library, book, &clear).unwrap();
    let detail = shared.server.core().book(library, book).unwrap();
    assert_eq!(
        (detail.row.series, detail.publisher, detail.description),
        (None, None, None)
    );
}

#[test]
fn taking_many_books_out_of_their_series_survives_the_socket() {
    let shared = a_book_with_details();
    let edit = BooksEdit {
        series: Some(None),
        ..BooksEdit::default()
    };
    let (library, book) = (&shared.library, shared.book);
    shared.socket.edit_books(library, &[book], &edit).unwrap();
    let detail = shared.server.core().book(library, book).unwrap();
    assert_eq!(detail.row.series, None);
}
