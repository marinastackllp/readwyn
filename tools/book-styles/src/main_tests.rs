use super::*;

use ryn_fixtures::books::{BookSpec, epub};

#[test]
fn the_time_of_the_books_names_each_book_that_does_not_open() {
    let dir = tempfile::tempdir().expect("a folder");
    let book = |id: &str| Book {
        id: id.into(),
        source: "path".into(),
        url: None,
        file: Some(
            dir.path()
                .join(format!("{id}.epub"))
                .to_string_lossy()
                .into_owned(),
        ),
        sha256: String::new(),
        licence: String::new(),
        styles: Vec::new(),
    };
    let books = ["no_zip", "opens", "not_fetched"].map(book);
    let write = |book: &Book, bytes: &[u8]| {
        std::fs::write(book.path().expect("a path"), bytes).expect("a file");
    };
    write(&books[0], b"no ZIP");
    write(&books[1], &epub(&BookSpec::new("Opens", "An Author")));

    assert_eq!(time(&books[1..2]), Ok(()));
    let error = time(&books).expect_err("two books do not open");
    let named = books
        .each_ref()
        .map(|b| error.lines().any(|l| l.starts_with(&format!("{}: ", b.id))));
    assert_eq!(named, [true, false, true], "{error}");
}
