use super::*;

#[test]
fn an_identifier_links_to_the_page_of_its_site() {
    assert_eq!(
        identifier_link("goodreads", "19089").as_deref(),
        Some("https://www.goodreads.com/book/show/19089")
    );
    assert_eq!(
        identifier_link("google", "aBc-12_x").as_deref(),
        Some("https://books.google.com/books?id=aBc-12_x")
    );
    assert_eq!(
        identifier_link("amazon", "B000FC1MCS").as_deref(),
        Some("https://www.amazon.com/dp/B000FC1MCS")
    );
    assert_eq!(identifier_link("isbn", "9780393974591"), None);
    assert_eq!(identifier_link("goodreads", ""), None);
    assert_eq!(identifier_link("goodreads", "1/../x"), None);
}

#[test]
fn the_origin_is_stored_with_its_kind() {
    let json = serde_json::to_value(BookOrigin::Calibre { book: 1207 }).unwrap();
    assert_eq!(json, serde_json::json!({"kind": "calibre", "book": 1207}));
    assert_eq!(BookOrigin::default(), BookOrigin::Added);
}
