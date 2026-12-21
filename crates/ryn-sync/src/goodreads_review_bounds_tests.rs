//! The bounds of what a review of Goodreads brings (`docs/security.md`, "Outbound
//! connections"): at most `MAX_BOOK_SHELVES` shelves of a book, no shelf name over
//! `MAX_SHELF_NAME`, and no text of a field that the sync does not read in the tree of a page.

use std::sync::Arc;

use ryn_http::FakeHttp;

use super::*;

fn review_with(inner: &str) -> RemoteBook {
    let text =
        format!("<review><id>9</id><book><id>42</id><title>T</title></book>{inner}</review>");
    parse_review(&xml::parse(&text).unwrap()).unwrap()
}

#[test]
fn sec_a_book_keeps_at_most_max_book_shelves_shelves_in_the_order_of_their_names() {
    // The shelves come in the reverse order of their names.
    let shelves: String = (0..MAX_BOOK_SHELVES + 500)
        .rev()
        .map(|i| format!(r#"<shelf name="s{i:05}" exclusive="false"/>"#))
        .collect();
    let book = review_with(&format!(
        r#"<shelves><shelf name="read" exclusive="true"/>{shelves}</shelves>"#
    ));
    assert_eq!(book.state.status, Some(ReadingStatus::Read));
    assert_eq!(book.state.shelves.len(), MAX_BOOK_SHELVES);
    assert_eq!(
        book.state.shelves.first().map(String::as_str),
        Some("s00000")
    );
    let last = format!("s{:05}", MAX_BOOK_SHELVES - 1);
    assert_eq!(book.state.shelves.last(), Some(&last));
}

#[test]
fn sec_a_shelf_name_over_max_shelf_name_is_no_shelf() {
    let longest = "l".repeat(MAX_SHELF_NAME);
    let too_long = "m".repeat(MAX_SHELF_NAME + 1);
    let book = review_with(&format!(
        r#"<shelves><shelf name="{longest}"/><shelf name="{too_long}"/></shelves>"#
    ));
    assert_eq!(book.state.shelves, [longest]);
}

/// A review with each field that `parse_review` reads, and a description that it does not.
const FULL_REVIEW: &str = "<review><id>9001</id><book><id type=\"integer\">42</id>\
    <isbn13>9780441013593</isbn13><title>Dune</title><description><![CDATA[A long text.]]></description>\
    <authors><author><id>1</id><name>Frank Herbert</name></author></authors></book>\
    <rating>4</rating><shelves><shelf name=\"read\" exclusive=\"true\"/>\
    <shelf name=\"favorites\" exclusive=\"false\"/></shelves>\
    <started_at>Mon Jan 01 10:00:00 +0000 2024</started_at>\
    <read_at>Wed Jan 03 10:00:00 -0800 2024</read_at>\
    <date_updated>Thu Jan 04 10:00:00 +0000 2024</date_updated>\
    <spoiler_flag>true</spoiler_flag><body>A classic.</body></review>";

#[test]
fn sec_the_review_list_keeps_only_the_texts_that_the_sync_reads() {
    let kept = xml::parse_reading(FULL_REVIEW, &reads_review_text).unwrap();
    let whole = xml::parse(FULL_REVIEW).unwrap();
    // The tree of the list gives the same book as a tree with each text.
    assert_eq!(parse_review(&kept).unwrap(), parse_review(&whole).unwrap());
    let book = parse_review(&kept).unwrap();
    assert_eq!(book.title, "Dune");
    assert_eq!(book.authors, ["Frank Herbert"]);
    assert_eq!(book.state.review.as_deref(), Some("A classic."));
    assert!(book.updated_at.is_some());
    // The description is no text of the tree.
    assert!(kept.at("book/description").unwrap().text.is_empty());
}

#[test]
fn sec_a_large_field_that_the_sync_does_not_read_does_not_stop_the_fetch() {
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        &format!("{BASE}/api/auth_user"),
        Response::ok(
            r#"<GoodreadsResponse><user id="42"><name>R</name></user></GoodreadsResponse>"#,
        ),
    );
    let description = "d".repeat(4 << 20);
    let list = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse>\
         <reviews start=\"1\" end=\"1\" total=\"1\"><review><id>9001</id><book><id>2002</id>\
         <title>Another Book</title><description><![CDATA[{description}]]></description></book>\
         <rating>3</rating></review></reviews></GoodreadsResponse>"
    );
    http.on(
        Method::Get,
        &format!("{BASE}/review/list/42.xml"),
        Response::ok(list),
    );
    let key = DeveloperKey {
        key: "test-key".to_owned(),
        secret: "test-secret".to_owned(),
    };
    let credentials = Credentials {
        token: "test-token".to_owned(),
        secret: "test-token-secret".to_owned(),
    };
    let books = GoodreadsService::new(http.clone(), key)
        .fetch_library(&credentials)
        .unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].title, "Another Book");
    assert_eq!(books[0].state.rating, Some(12));
}
