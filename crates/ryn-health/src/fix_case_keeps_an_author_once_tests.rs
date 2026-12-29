use super::*;
use crate::test_rows::complete_row;

#[test]
fn an_author_in_capitals_and_in_normal_case_is_one_author_after_the_fix() {
    let rows = [complete_row(1, "Emma", &["JANE AUSTEN", "Jane Austen"])];
    let request = FixRequest::Case {
        book: Some(BookId(1)),
    };
    let preview = preview(&rows, &request, &|_, _| true).unwrap();
    assert_eq!(preview.changes[0].after, "Jane Austen");
    assert_eq!(
        events(&rows, &preview.changes).unwrap(),
        [Event::AuthorsSet {
            book: BookId(1),
            authors: vec!["Jane Austen".into()],
        }]
    );
}
