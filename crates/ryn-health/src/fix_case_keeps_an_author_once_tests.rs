use ryn_api::{Format, Timestamp};

use super::*;

#[test]
fn an_author_in_capitals_and_in_normal_case_is_one_author_after_the_fix() {
    let row = HealthRow {
        id: BookId(1),
        title: "Emma".into(),
        authors: vec!["JANE AUSTEN".into(), "Jane Austen".into()],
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
    };
    let rows = [row];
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
