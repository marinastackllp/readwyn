use std::collections::HashSet;

use super::*;
use crate::test_rows::complete_row;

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
        let mut book = complete_row(1, "Middlemarch", &["George Eliot"]);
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
