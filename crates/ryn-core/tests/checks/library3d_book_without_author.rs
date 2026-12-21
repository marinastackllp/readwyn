//! A book without an author (stored as "Unknown") stands after the authors of its genre in
//! the 3D library, not among them at "U" (`docs/library/3d.md`, "Order of the books": "Books without an author stand after the
//! authors of their genre, by title").

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookEdit, Genre, LibraryId};
use support::Env;

fn library(env: &Env) -> LibraryId {
    ryn_fixtures::calibre::write_standard_library(&env.paths.home.join("Calibre Library"));
    env.core.import_calibre(None).unwrap().library.id
}

#[test]
fn a_book_without_an_author_stands_after_the_authors_of_its_genre() {
    let env = Env::new();
    let lib = library(&env);
    let books = env.core.library_3d_books(&lib).unwrap();
    let id_of = |title: &str| {
        books
            .iter()
            .find(|b| b.title == title)
            .unwrap_or_else(|| panic!("no book {title}"))
            .id
    };
    let dune = id_of("Dune");
    // A book whose author the user clears in Edit details.
    let notes = id_of("Emma");

    // Both books go to one section. Dune gets an author whose surname sorts after "U".
    env.core
        .edit_details(
            &lib,
            dune,
            &BookEdit {
                authors: Some(vec!["Kurt Vonnegut".into()]),
                section: Some(Some(Genre::Poetry)),
                ..BookEdit::default()
            },
        )
        .unwrap();
    // The user clears the author in Edit details: the book has no author.
    env.core
        .edit_details(
            &lib,
            notes,
            &BookEdit {
                authors: Some(Vec::new()),
                section: Some(Some(Genre::Poetry)),
                ..BookEdit::default()
            },
        )
        .unwrap();

    let books = env.core.library_3d_books(&lib).unwrap();
    let order = ryn_library3d::order::shelf_order(&books);
    let place = |id| {
        order
            .iter()
            .position(|s| books[s.book].id == id)
            .unwrap_or_else(|| panic!("no place for book {id:?}"))
    };
    let notes_book = books.iter().find(|b| b.id == notes).unwrap();
    assert!(
        place(notes) > place(dune),
        "the book without an author (authors {:?}, surname {:?}) stands before the books of \
         Kurt Vonnegut in its section: the 3D library sorts the stored name \"Unknown\" as \
         the surname of an author, at \"U\", and not after the authors of the genre",
        notes_book.authors,
        notes_book.surname
    );
}
