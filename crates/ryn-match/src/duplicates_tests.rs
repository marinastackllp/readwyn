use std::collections::HashMap;

use ryn_api::{SeriesRef, Timestamp};

use super::*;

fn row(id: u64, title: &str, author: &str) -> HealthRow {
    HealthRow {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        series: None,
        pubdate: None,
        languages: vec!["eng".into()],
        identifiers: HashMap::new(),
        cover: None,
        description: false,
        publisher: false,
        genre: false,
        page_count: None,
        formats: vec![Format::Epub],
        size: 0,
        volume: None,
        print: None,
        cover_height: None,
        cover_chosen: false,
        cover_settled: false,
        added_at: Timestamp(0),
    }
}

#[test]
fn groups_come_strongest_first_and_a_weaker_group_inside_a_stronger_one_goes() {
    let mut a = row(1, "Dune", "Frank Herbert");
    let mut b = row(2, "Dune", "Herbert, Frank");
    a.identifiers.insert("isbn".into(), "0441013597".into());
    b.identifiers.insert("isbn".into(), "9780441013593".into());
    let c = row(3, "Dune: Deluxe Edition", "Frank Herbert");
    let d = row(4, "Emma", "Jane Austen");
    let groups = groups(&[a, b, c, d], &NotDuplicateMarks::default());
    assert_eq!(groups.len(), 2, "{groups:?}");
    assert_eq!(groups[0].strength, MatchStrength::SameEdition);
    assert_eq!(groups[0].reason, "ISBN 9780441013593");
    assert_eq!(groups[0].books, vec![BookId(1), BookId(2)]);
    assert_eq!(groups[1].strength, MatchStrength::OtherEdition);
    assert_eq!(groups[1].books, vec![BookId(1), BookId(2), BookId(3)]);
}

#[test]
fn a_pair_shows_once_if_one_of_its_books_is_also_in_a_stronger_group() {
    let print = Some("0123456789abcdef".repeat(4));
    let mut a = row(1, "Dune Deluxe", "Frank Herbert");
    let mut b = row(2, "Dune", "Frank Herbert");
    let mut c = row(3, "Dune", "Frank Herbert");
    a.identifiers.insert("isbn".into(), "9780441013593".into());
    b.identifiers.insert("isbn".into(), "9780441013593".into());
    b.print = print.clone();
    c.print = print;
    let groups = groups(&[a, b, c], &NotDuplicateMarks::default());
    let found: Vec<_> = groups
        .iter()
        .map(|g| (g.strength, g.books.clone()))
        .collect();
    assert_eq!(
        found,
        [
            (MatchStrength::SameEdition, vec![BookId(1), BookId(2)]),
            (MatchStrength::SameText, vec![BookId(2), BookId(3)]),
        ]
    );
}

#[test]
fn two_editions_of_one_open_library_work_are_the_same_book() {
    let mut a = row(1, "Der Prozess", "Franz Kafka");
    let mut b = row(2, "The Trial", "Franz Kafka");
    a.identifiers
        .insert("openlibrary_work".into(), "OL1384095W".into());
    b.identifiers
        .insert("openlibrary_work".into(), "ol1384095w".into());
    let groups = groups(&[a.clone(), b.clone()], &NotDuplicateMarks::default());
    assert_eq!(groups.len(), 1, "{groups:?}");
    assert_eq!(groups[0].strength, MatchStrength::OtherEdition);
    assert_eq!(groups[0].reason, "Open Library work OL1384095W");
    let index = MatchIndex::new(&[a]);
    let keys = row_keys_with(&b, &mut HashMap::new());
    assert_eq!(
        index.find(&keys),
        Some((BookId(1), MatchStrength::OtherEdition))
    );
}

#[test]
fn not_duplicates_keeps_two_books_apart() {
    let a = row(1, "Emma", "Jane Austen");
    let b = row(2, "Emma", "Jane Austen");
    assert_eq!(
        groups(&[a.clone(), b.clone()], &NotDuplicateMarks::default()).len(),
        1
    );
    assert!(groups(&[a, b], &NotDuplicateMarks::from_marks(&[&[1, 2]])).is_empty());
}

#[test]
fn a_comic_matches_only_by_series_number_and_volume() {
    let mut a = row(1, "Saga #1", "Brian K. Vaughan");
    let mut b = row(2, "Saga Chapter One", "Vaughan, Brian K.");
    let mut c = row(3, "Saga #1", "Brian K. Vaughan");
    for r in [&mut a, &mut b, &mut c] {
        r.formats = vec![Format::Cbz];
        r.series = Some(SeriesRef {
            name: "Saga".into(),
            index: 1.0,
        });
    }
    c.volume = Some("2".into());
    let groups = groups(&[a, b, c], &NotDuplicateMarks::default());
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].books, vec![BookId(1), BookId(2)]);
    assert_eq!(groups[0].reason, "Same series, number, and volume");
}

#[test]
fn a_book_with_a_comic_and_a_text_makes_no_group_with_a_text() {
    let mut texts = [1, 2, 3].map(|id| row(id, "Persepolis", "Marjane Satrapi"));
    for r in &mut texts {
        r.identifiers.insert("isbn".into(), "9780375714573".into());
    }
    texts[2].formats = vec![Format::Epub, Format::Cbz];
    let groups = groups(&texts, &NotDuplicateMarks::default());
    let books: Vec<_> = groups.into_iter().map(|group| group.books).collect();
    assert_eq!(books, [[BookId(1), BookId(2)]]);
}

#[test]
fn books_with_details_that_name_no_book_make_no_group() {
    let nameless = |id| HealthRow {
        authors: Vec::new(),
        ..row(id, "Emma", "")
    };
    let no_isbn = |id, title| {
        let mut row = row(id, title, "Jane Austen");
        row.identifiers.insert("isbn".into(), "0000000000".into());
        row
    };
    let many = |count| (1..=count).map(|id| row(id, "Collected Works", "Various"));
    for (what, rows) in [
        ("no title", vec![row(1, "", "Homer"), row(2, "", "Homer")]),
        (
            "the title Untitled",
            vec![row(1, "Untitled", "Homer"), row(2, "Untitled", "Homer")],
        ),
        ("no author", vec![nameless(1), nameless(2)]),
        (
            "an ISBN of zeros",
            vec![no_isbn(1, "Emma"), no_isbn(2, "Persuasion")],
        ),
        ("300 books of one title", many(300).collect()),
    ] {
        let groups = groups(&rows, &NotDuplicateMarks::default());
        assert!(groups.is_empty(), "{what}: {groups:?}");
    }
}

#[test]
fn groups_of_one_strength_come_in_the_order_of_their_titles() {
    let rows = [
        row(1, "Persuasion", "Jane Austen"),
        row(2, "Emma", "Jane Austen"),
        row(3, "emma", "Austen, Jane"),
        row(4, "Persuasion", "Austen, Jane"),
        row(5, "Dune", "Frank Herbert"),
        row(6, "Dune", "Herbert, Frank"),
    ];
    let books: Vec<_> = groups(&rows, &NotDuplicateMarks::default())
        .into_iter()
        .map(|group| group.books)
        .collect();
    assert_eq!(
        books,
        [
            [BookId(5), BookId(6)],
            [BookId(2), BookId(3)],
            [BookId(1), BookId(4)]
        ]
    );
}
