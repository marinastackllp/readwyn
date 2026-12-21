use super::*;

#[test]
fn parses_goodreads_dates_with_offsets() {
    assert_eq!(
        parse_goodreads_date("Wed Jan 03 10:00:00 -0800 2024"),
        Timestamp::parse_rfc3339("2024-01-03T18:00:00Z")
    );
    assert_eq!(
        parse_goodreads_date(" Fri Feb 09 07:05:09 +0530 2024 "),
        Timestamp::parse_rfc3339("2024-02-09T01:35:09Z")
    );
    assert_eq!(parse_goodreads_date(""), None);
    assert_eq!(parse_goodreads_date("not a date"), None);
}

fn review_with_shelves(shelves: &str) -> RemoteBook {
    let text = format!(
        "<review><id>9</id><book><id>42</id><title>T</title></book>\
             <shelves>{shelves}</shelves></review>"
    );
    parse_review(&xml::parse(&text).unwrap()).unwrap()
}

#[test]
fn only_an_exclusive_shelf_sets_the_status() {
    let exclusive = r#"<shelf name="read" exclusive="true"/>"#;
    let normal = r#"<shelf name="next-up" exclusive="false"/>"#;
    for shelves in [
        format!("{exclusive}{normal}"),
        format!("{normal}{exclusive}"),
    ] {
        let book = review_with_shelves(&shelves);
        assert_eq!(book.state.status, Some(ReadingStatus::Read), "{shelves}");
        assert!(book.state.shelves.is_empty(), "{shelves}");
    }
    let book = review_with_shelves(normal);
    assert_eq!(book.state.status, None);
    assert!(book.state.shelves.is_empty());
    let book = review_with_shelves(r#"<shelf name="to-read"/>"#);
    assert_eq!(book.state.status, Some(ReadingStatus::ToRead));
    assert!(book.state.shelves.is_empty());
}
