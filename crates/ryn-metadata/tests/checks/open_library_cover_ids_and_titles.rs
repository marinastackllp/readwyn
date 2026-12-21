use std::collections::BTreeMap;
use std::sync::Arc;

use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{LookupQuery, MetadataSource, OpenLibrarySource};

const ISBN_URL: &str = "https://openlibrary.org/isbn/9780441172719.json";
const SEARCH_URL: &str = "https://openlibrary.org/search.json?";
const RIGHT_WORK_URL: &str = "https://openlibrary.org/works/OL2W.json";
const WRONG_WORK_URL: &str = "https://openlibrary.org/works/OL1W.json";

fn query(title: &str, identifiers: &[(&str, &str)]) -> LookupQuery {
    LookupQuery {
        title: title.to_owned(),
        authors: Vec::new(),
        identifiers: identifiers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// A cover ID of 0 is no cover: the source takes the next positive ID.
#[test]
fn mut_a_cover_id_of_zero_is_skipped() {
    let http = Arc::new(FakeHttp::new());
    let edition = r#"{"key":"/books/OL22597282M","covers":[0,15166231]}"#;
    http.on(Method::Get, ISBN_URL, Response::ok(edition));

    let metadata = OpenLibrarySource::new(http.clone())
        .fetch(&query("Dune", &[("isbn", "9780441172719")]))
        .unwrap()
        .expect("the edition is found");

    assert_eq!(
        metadata.cover_urls,
        vec![
            "https://covers.openlibrary.org/b/id/15166231.jpg?default=false".to_owned(),
            "https://covers.openlibrary.org/b/id/15166231-L.jpg?default=false".to_owned(),
        ]
    );
}

/// A title that is all in parentheses is not a series suffix: it stays, so another
/// title in parentheses does not match it.
#[test]
fn mut_a_title_all_in_parentheses_keeps_its_parentheses() {
    let http = Arc::new(FakeHttp::new());
    let search = r#"{"docs":[
        {"key":"/works/OL1W","title":"(Other)"},
        {"key":"/works/OL2W","title":"(Untitled)"}
    ]}"#;
    http.on(Method::Get, SEARCH_URL, Response::ok(search));
    http.on(
        Method::Get,
        WRONG_WORK_URL,
        Response::ok(r#"{"key":"/works/OL1W","description":"The wrong one."}"#),
    );
    http.on(
        Method::Get,
        RIGHT_WORK_URL,
        Response::ok(r#"{"key":"/works/OL2W","description":"The right one."}"#),
    );

    let metadata = OpenLibrarySource::new(http.clone())
        .fetch(&query("(Untitled)", &[]))
        .unwrap()
        .expect("the search finds the title");

    assert_eq!(
        metadata.description.as_deref(),
        Some("<p>The right one.</p>")
    );
    assert_eq!(http.requests_to(Method::Get, RIGHT_WORK_URL).len(), 1);
    assert!(http.requests_to(Method::Get, WRONG_WORK_URL).is_empty());
}
