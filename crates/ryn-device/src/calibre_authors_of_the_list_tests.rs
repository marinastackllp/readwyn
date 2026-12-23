//! A device book whose own data names no author (a PDF, or a file that the device has not
//! imported yet) takes its authors from calibre's list for the match by the title.

use super::*;

fn library(id: u64, author: &str) -> LibraryBook {
    LibraryBook {
        id: BookId(id),
        title: "Emma".into(),
        authors: vec![author.into()],
        device_path: None,
        calibre_uuid: None,
    }
}

/// The library books that match `Books/Emma.pdf`, whose entry in calibre's list has the JSON
/// value `authors`.
fn matched(authors: &str, library: &[LibraryBook]) -> Vec<BookId> {
    let list = format!(
        r#"[{{"lpath": "Books/Emma.pdf", "title": "Emma", "uuid": "u-other", "authors": {authors}}}]"#
    );
    let calibre = parse_calibre_list(list.as_bytes(), false);
    assert_eq!(calibre.len(), 1);
    let device = [DeviceBook {
        path: "Books/Emma.pdf".into(),
        on_card: false,
        title: "Emma".into(),
        attribution: None,
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: false,
        content_id: String::new(),
    }];
    match_books(&device, library, &calibre)
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

#[test]
fn a_book_of_another_author_in_the_list_does_not_match() {
    let austen = [library(3, "Jane Austen")];
    assert_eq!(matched(r#"["Alexander McCall Smith"]"#, &austen), []);
    assert_eq!(matched(r#"["Jane Austen"]"#, &austen), [BookId(3)]);
    assert_eq!(
        matched(r#"["Fay Weldon", "Jane Austen"]"#, &austen),
        [BookId(3)]
    );
}

#[test]
fn the_author_in_the_list_picks_one_of_two_books_of_the_title() {
    let both = [
        library(3, "Jane Austen"),
        library(4, "Alexander McCall Smith"),
    ];
    assert_eq!(matched(r#"["Alexander McCall Smith"]"#, &both), [BookId(4)]);
}

#[test]
fn an_entry_without_authors_matches_by_the_title() {
    let austen = [library(3, "Jane Austen")];
    for authors in ["null", "[]", r#"["", " "]"#, "[1, null, {}]", "7"] {
        assert_eq!(matched(authors, &austen), [BookId(3)], "{authors}");
    }
}

#[test]
fn a_deep_list_in_the_authors_does_not_drop_the_list() {
    let deep = format!(
        r#"[{}{}, "Alexander McCall Smith"]"#,
        "[".repeat(1000),
        "]".repeat(1000)
    );
    assert_eq!(matched(&deep, &[library(3, "Jane Austen")]), []);
}
