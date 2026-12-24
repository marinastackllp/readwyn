use super::*;

use ryn_fixtures::books::{BookSpec, epub};

fn book(id: &str) -> Book {
    Book {
        id: id.into(),
        source: "path".into(),
        url: None,
        file: None,
        sha256: String::new(),
        licence: String::new(),
        styles: Vec::new(),
    }
}

#[test]
fn a_command_with_a_failed_book_names_it_and_fails_after_the_other_books() {
    let books = ["first", "broken", "last"].map(book);
    let mut ran = Vec::new();
    let mut each_of = |books: &[Book]| {
        each(books, "readwyn", |book, _| {
            ran.push(book.id.clone());
            if book.id == "broken" {
                Err("no ZIP".into())
            } else {
                Ok("done".into())
            }
        })
    };
    assert_eq!(each_of(&books[..1]), Ok(()));
    let error = each_of(&books).expect_err("one book failed");
    assert_eq!(ran, ["first", "first", "broken", "last"]);
    let named = books.each_ref().map(|b| error.contains(&b.id));
    assert_eq!(named, [false, true, false], "{error}");
}

#[test]
fn fetch_takes_only_the_ids_of_the_list() {
    let list = ["a", "b"].map(book);
    let ids = ["a", "wrong"].map(String::from);
    let of = |ids: &[&String]| chosen(&list, ids);
    assert_eq!(of(&[]), Ok(list.to_vec()));
    assert_eq!(of(&[&ids[0]]), Ok(list[..1].to_vec()));
    assert_eq!(of(&[&ids[0], &ids[1]]), Err("no book wrong".into()));
}

#[test]
fn the_time_of_the_books_names_each_book_that_does_not_open() {
    let dir = tempfile::tempdir().expect("a folder");
    let books = ["no_zip", "opens", "not_fetched"].map(|id| Book {
        file: Some(
            dir.path()
                .join(format!("{id}.epub"))
                .to_string_lossy()
                .into_owned(),
        ),
        ..book(id)
    });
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
