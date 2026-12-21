//! A device book matches a library book by its title only if the authors do not
//! disagree: a book of the same title by another author is another book.

use super::*;

fn library(title: &str, authors: &[&str]) -> Vec<LibraryBook> {
    vec![LibraryBook {
        id: BookId(3),
        title: title.into(),
        authors: authors.iter().map(|a| (*a).to_owned()).collect(),
        device_path: None,
        calibre_uuid: None,
    }]
}

fn device(title: &str, attribution: Option<&str>) -> Vec<DeviceBook> {
    vec![DeviceBook {
        path: "Books/book.epub".into(),
        on_card: false,
        title: title.into(),
        attribution: attribution.map(str::to_owned),
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: String::new(),
    }]
}

fn matched(device_books: &[DeviceBook], library_books: &[LibraryBook]) -> bool {
    !match_books(device_books, library_books, &[]).is_empty()
}

#[test]
fn a_book_of_the_same_title_by_another_author_does_not_match() {
    let emma = library("Emma", &["Jane Austen"]);
    assert!(!matched(
        &device("Emma", Some("Alexander McCall Smith")),
        &emma
    ));
}

#[test]
fn the_same_author_in_another_form_matches() {
    let emma = library("Emma", &["Jane Austen"]);
    for attribution in [
        "Jane Austen",
        "Austen, Jane",
        "JANE AUSTEN",
        "Jane Austen, Fay Weldon",
    ] {
        assert!(
            matched(&device("Emma", Some(attribution)), &emma),
            "{attribution}"
        );
    }
    let hobbit = library("The Hobbit", &["J. R. R. Tolkien"]);
    assert!(matched(
        &device("The Hobbit", Some("J.R.R. Tolkien")),
        &hobbit
    ));
}

#[test]
fn a_title_without_an_author_on_either_side_still_matches() {
    let emma = library("Emma", &["Jane Austen"]);
    assert!(matched(&device("Emma", None), &emma));
    assert!(matched(&device("Emma", Some("  ")), &emma));
    assert!(matched(
        &device("Emma", Some("Someone")),
        &library("Emma", &[])
    ));
}
