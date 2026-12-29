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

#[test]
fn a_custom_exclusive_shelf_is_no_status_and_no_shelf_of_the_library() {
    let book = review_with_shelves(
        r#"<shelf name="abandoned" exclusive="true"/><shelf name="sci-fi" exclusive="false"/>"#,
    );
    assert_eq!(book.state.status, None);
    assert_eq!(book.state.shelves, ["sci-fi"]);
    assert_eq!(book.exclusive_shelf.as_deref(), Some("abandoned"));
}

#[test]
fn a_date_read_that_does_not_read_is_not_a_missing_date() {
    let read_at = |text: &str| {
        let text = format!(
            "<review><id>1</id><book><id>50</id><title>T</title></book><rating>0</rating>\
             <read_at>{text}</read_at></review>"
        );
        parse_review(&xml::parse(&text).unwrap()).map(|book| book.state.read_at)
    };
    assert_eq!(read_at("").unwrap(), None);
    let error = read_at("2024-01-03T20:00:00Z").unwrap_err();
    assert!(matches!(error, SyncError::Parse(_)), "{error:?}");
}

#[test]
fn the_dates_of_a_read_are_the_days_that_goodreads_writes() {
    let text = "<review><id>1</id><book><id>50</id><title>T</title></book><rating>0</rating>\
         <started_at>Mon Jan 01 23:30:00 -0800 2024</started_at>\
         <read_at>Wed Jan 03 20:00:00 -0800 2024</read_at>\
         <date_updated>Thu Jan 04 20:00:00 -0800 2024</date_updated></review>";
    let book = parse_review(&xml::parse(text).unwrap()).unwrap();
    let time = Timestamp::parse_rfc3339;
    assert_eq!(book.state.started_at, time("2024-01-01T00:00:00Z"));
    assert_eq!(book.state.read_at, time("2024-01-03T00:00:00Z"));
    assert_eq!(book.updated_at, time("2024-01-05T04:00:00Z"));
}

/// The API gives the first 300 characters of a review and does not count its line breaks.
#[test]
fn a_review_of_300_characters_can_be_cut_and_line_breaks_do_not_count() {
    let cut = |body: &str| {
        let text = format!(
            "<review><id>1</id><book><id>50</id><title>T</title></book>\
             <body><![CDATA[{body}]]></body></review>"
        );
        parse_review(&xml::parse(&text).unwrap())
            .unwrap()
            .review_cut
    };
    assert!(cut(&"x".repeat(300)));
    assert!(cut(&format!("{}{}", "x".repeat(150), " x".repeat(75))));
    assert!(!cut(&"x".repeat(280)));
    for line_break in ["<br />", "<br/>"] {
        let lines = |n: usize| format!("x{line_break}").repeat(n);
        assert!(cut(&lines(300)), "{line_break}");
        assert!(!cut(&lines(280)), "{line_break}");
    }
}
