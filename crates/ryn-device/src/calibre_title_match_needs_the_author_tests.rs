use super::*;

fn library(title: &str, authors: &[&str]) -> Vec<LibraryBook> {
    vec![LibraryBook {
        id: BookId(3),
        title: title.into(),
        authors: authors.iter().map(|a| (*a).to_owned()).collect(),
        device_path: None,
        calibre_uuid: None,
        comic: false,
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

#[test]
fn a_title_with_other_signs_of_a_programming_language_is_another_book() {
    let titles = [
        "C How to Program",
        "C++ How to Program",
        "C# How to Program",
        "C＃ How to Program",
    ];
    for (of_library, of_device) in [(0, 1), (0, 2), (0, 3), (1, 0), (1, 2), (2, 1)] {
        let books = library(titles[of_library], &["Paul Deitel"]);
        let on_device = device(titles[of_device], Some("Paul Deitel"));
        assert!(
            !matched(&on_device, &books),
            "{} is not {}",
            titles[of_device],
            titles[of_library]
        );
    }
    assert!(matched(
        &device("c++ how to program", Some("Paul Deitel")),
        &library("C++: How to Program", &["Paul Deitel"])
    ));
}

#[test]
fn of_two_books_of_one_author_the_one_with_the_title_of_the_device_matches() {
    for titles in [
        ["C How to Program", "C++ How to Program"],
        ["What If", "What If?"],
    ] {
        let mut books = library(titles[0], &["Some Author"]);
        books.extend(library(titles[1], &["Some Author"]));
        books[1].id = BookId(4);
        for (title, id) in titles.into_iter().zip([3, 4]) {
            let on_device = device(&title.to_uppercase(), Some("Some Author"));
            let found = match_books(&on_device, &books, &[]);
            assert_eq!(found.len(), 1, "{title}");
            assert_eq!(found[0].0, BookId(id), "{title}");
        }
    }
}

#[test]
fn a_calibre_number_counts_only_with_the_signs_of_the_title() {
    let books = library("C How to Program", &["Paul Deitel"]);
    let calibre = [CalibreEntry {
        lpath: "Books/book.epub".into(),
        on_card: false,
        uuid: None,
        application_id: Some(3),
        title: "C++ How to Program".into(),
        authors: Some("Paul Deitel".into()),
    }];
    let on_device = device("C++ How to Program", Some("Paul Deitel"));
    assert!(match_books(&on_device, &books, &calibre).is_empty());
}
