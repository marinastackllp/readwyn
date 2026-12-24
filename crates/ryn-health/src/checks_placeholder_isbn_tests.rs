use std::collections::{HashMap, HashSet};

use ryn_api::{Format, Timestamp};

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
        description: true,
        publisher: true,
        genre: true,
        page_count: Some(100),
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
fn an_isbn_that_no_book_can_have_is_listed_as_invalid() {
    for (isbn, detail) in [
        ("0000000000", "No book has the ISBN 0000000000"),
        ("0000000000000", "No book has the ISBN 0000000000000"),
        ("5901234123457", "No book has the ISBN 5901234123457"),
        (
            "9780141439548",
            "ISBN 9780141439548 has a wrong check digit",
        ),
    ] {
        let mut book = row(1, "Middlemarch", "George Eliot");
        book.identifiers.insert("isbn".into(), isbn.into());
        let found = run(&[book], &[], &FileFacts::default(), &HashSet::new());
        let details: Vec<&str> = found
            .get(&Check::InvalidIsbn)
            .into_iter()
            .flatten()
            .map(|f| f.detail.as_str())
            .collect();
        assert_eq!(details, [detail], "{isbn}");
    }
}
