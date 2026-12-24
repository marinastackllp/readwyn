use std::sync::Arc;

use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{GoogleBooksSource, LookupQuery, MetadataSource, OpenLibrarySource, fetch_all};

const SEARCH_URL: &str = "https://openlibrary.org/search.json?";
const VOLUMES_URL: &str = "https://www.googleapis.com/books/v1/volumes?q=";
const GOOD_EDITION: &str = r#"{"key":"/books/OL1M","works":[{"key":"/works/OL1W"}],"number_of_pages":120,"covers":[1001]}"#;
const GOOD_WORK: &str = r#"{"key":"/works/OL1W","type":{"key":"/type/work"},"description":"A quiet book.","subjects":["Fiction"]}"#;

fn by_title() -> LookupQuery {
    LookupQuery {
        title: "Zoo Book".into(),
        authors: Vec::new(),
        identifiers: Default::default(),
    }
}

fn search(doc: &str) -> String {
    format!(r#"{{"numFound":1,"docs":[{doc}]}}"#)
}

fn urls(http: &FakeHttp) -> Vec<String> {
    http.requests().into_iter().map(|r| r.url).collect()
}

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    ryn_fixtures::books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], width, height)
}

#[test]
fn sec_a_work_key_that_climbs_out_of_the_works_builds_no_request() {
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        SEARCH_URL,
        Response::ok(search(
            r#"{"key":"/works/OL1W","title":"Zoo Book","cover_edition_key":"OL1M"}"#,
        )),
    );
    http.on(
        Method::Get,
        "https://openlibrary.org/books/OL1M.json",
        Response::ok(
            r#"{"key":"/books/OL1M","works":[{"key":"/works/../../people/zoo/lists/OL1L/delete"}],"number_of_pages":120}"#,
        ),
    );
    let metadata = OpenLibrarySource::new(http.clone())
        .fetch(&by_title())
        .unwrap()
        .unwrap();
    assert_eq!(metadata.page_count, Some(120));
    assert!(
        urls(&http)
            .iter()
            .all(|url| !url.contains("..") && !url.contains("people"))
    );
}

#[test]
fn sec_a_search_key_with_encoded_dots_and_a_query_builds_no_request() {
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        SEARCH_URL,
        Response::ok(search(
            r#"{"key":"/works/%2e%2e/%2e%2e/account/logout?redirect=/#","title":"Zoo Book"}"#,
        )),
    );
    let result = OpenLibrarySource::new(http.clone())
        .fetch(&by_title())
        .unwrap();
    assert_eq!(result, None);
    assert_eq!(urls(&http).len(), 1, "{:?}", urls(&http));
}

#[test]
fn sec_an_edition_key_with_parent_parts_is_no_identifier_and_no_request() {
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        SEARCH_URL,
        Response::ok(search(
            r#"{"key":"/works/OL1W","title":"Zoo Book","cover_edition_key":"../../people/zoo/lists/OL1L/seeds","cover_i":1001}"#,
        )),
    );
    http.on(
        Method::Get,
        "https://openlibrary.org/works/OL1W.json",
        Response::ok(GOOD_WORK),
    );
    let metadata = OpenLibrarySource::new(http.clone())
        .fetch(&by_title())
        .unwrap()
        .unwrap();
    assert!(urls(&http).iter().all(|url| !url.contains("people")));
    assert_eq!(metadata.cover_urls.len(), 2);

    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        "https://openlibrary.org/books/OL1M.json",
        Response::ok(r#"{"key":"/books/../../../../etc/passwd","works":[{"key":"/works/OL1W"}]}"#),
    );
    let query = LookupQuery {
        identifiers: [("openlibrary".to_owned(), "OL1M".to_owned())].into(),
        ..by_title()
    };
    let metadata = OpenLibrarySource::new(http.clone())
        .fetch(&query)
        .unwrap()
        .unwrap();
    assert!(!metadata.identifiers.contains_key("openlibrary"));
    let http = Arc::new(FakeHttp::new());
    let query = LookupQuery {
        identifiers: [("openlibrary".to_owned(), "../../etc/passwd".to_owned())].into(),
        ..by_title()
    };
    let _ = OpenLibrarySource::new(http.clone()).fetch(&query);
    assert!(urls(&http).iter().all(|url| !url.contains("passwd")));
}

#[test]
fn sec_a_record_of_another_type_or_a_broken_work_keeps_the_values_of_the_edition() {
    for work in [
        r#"{"key":"/authors/OL1A","type":{"key":"/type/author"},"description":"AUTHOR","subjects":["Author Genre"]}"#.to_owned(),
        format!(
            r#"{{"key":"/works/OL1W","description":{}"deep"{}}}"#,
            r#"{"value":"#.repeat(100_000),
            "}".repeat(100_000)
        ),
    ] {
        let http = Arc::new(FakeHttp::new());
        http.on(
            Method::Get,
            SEARCH_URL,
            Response::ok(search(r#"{"key":"/works/OL1W","title":"Zoo Book","cover_edition_key":"OL1M"}"#)),
        );
        http.on(Method::Get, "https://openlibrary.org/books/OL1M.json", Response::ok(GOOD_EDITION));
        http.on(Method::Get, "https://openlibrary.org/works/OL1W.json", Response::ok(work));
        let metadata = OpenLibrarySource::new(http.clone())
            .fetch(&by_title())
            .unwrap()
            .unwrap();
        assert_eq!(metadata.page_count, Some(120));
        assert_eq!(metadata.description, None);
        assert!(metadata.genres.is_empty());
        assert_eq!(metadata.cover_urls.len(), 2);
    }
}

#[test]
fn sec_identifiers_of_an_answer_are_stored_only_in_their_checked_form() {
    for (isbn_13, isbn_10, goodreads) in [
        (
            "9780306406157\r\nTitle: Forged\r\n",
            "0306406152\"/><dc:title>",
            "1001&name=read",
        ),
        (
            "978\u{200b}0306406157",
            "\u{ff10}306406152",
            "1001\u{202e}9",
        ),
        ("0000000000001", "9999999990", "x"),
    ] {
        let http = Arc::new(FakeHttp::new());
        let edition = serde_json::json!({
            "key": "/books/OL1M",
            "isbn_13": [isbn_13],
            "isbn_10": [isbn_10],
            "identifiers": { "goodreads": [goodreads, "77"] },
        });
        http.on(
            Method::Get,
            "https://openlibrary.org/books/OL1M.json",
            Response::ok(edition.to_string()),
        );
        let query = LookupQuery {
            identifiers: [("openlibrary".to_owned(), "OL1M".to_owned())].into(),
            ..by_title()
        };
        let metadata = OpenLibrarySource::new(http).fetch(&query).unwrap().unwrap();
        assert!(!metadata.identifiers.contains_key("isbn"), "{isbn_13:?}");
        assert!(
            !metadata.identifiers.contains_key("goodreads"),
            "{goodreads:?}"
        );
    }
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        "https://openlibrary.org/books/OL1M.json",
        Response::ok(r#"{"key":"/books/OL1M","isbn_13":["978-0-306-40615-7"],"identifiers":{"goodreads":["1001"]}}"#),
    );
    let query = LookupQuery {
        identifiers: [("openlibrary".to_owned(), "OL1M".to_owned())].into(),
        ..by_title()
    };
    let metadata = OpenLibrarySource::new(http).fetch(&query).unwrap().unwrap();
    assert_eq!(metadata.identifiers["isbn"], "9780306406157");
    assert_eq!(metadata.identifiers["goodreads"], "1001");
}

#[test]
fn sec_a_search_reads_only_the_results_that_it_asked_for() {
    let mut docs = String::from(r#"{"numFound":4,"docs":["#);
    for _ in 0..10 {
        docs.push_str(r#"{"title":"x"},"#);
    }
    docs.push_str(r#"{"key":"/works/OL1W","title":"Zoo Book","cover_edition_key":"OL1M"}]}"#);
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, SEARCH_URL, Response::ok(docs));
    let result = OpenLibrarySource::new(http.clone())
        .fetch(&by_title())
        .unwrap();
    assert_eq!(result, None);
    assert_eq!(urls(&http).len(), 1);
}

fn google(volume: serde_json::Value, large: Option<serde_json::Value>) -> Arc<FakeHttp> {
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        VOLUMES_URL,
        Response::ok(serde_json::json!({ "totalItems": 1, "items": [volume] }).to_string()),
    );
    if let Some(large) = large {
        http.on(
            Method::Get,
            "https://www.googleapis.com/books/v1/volumes/zooVOL1",
            Response::ok(large.to_string()),
        );
    }
    http
}

#[test]
fn sec_a_google_description_keeps_only_plain_formatting() {
    let http = google(
        serde_json::json!({
            "id": "zooVOL1",
            "volumeInfo": {
                "title": "Zoo Book",
                "description": "<p onmouseover=\"x\">A quiet book.</p><script>alert(1)</script>\
                    <img src=\"https://tracker.zoo.invalid/p.gif\"><a href=\"javascript:alert(2)\">More</a>\
                    <form action=\"https://zoo.invalid/\"></form><a href=\"readwyn://x\">R</a>\
                    <img src=\"file:///etc/passwd\">"
            }
        }),
        None,
    );
    let metadata = GoogleBooksSource::new(http, None)
        .fetch(&by_title())
        .unwrap()
        .unwrap();
    assert_eq!(
        metadata.description.as_deref(),
        Some("<p>A quiet book.</p>MoreR")
    );
}

#[test]
fn a_list_in_a_google_description_keeps_its_items_apart() {
    let http = google(
        serde_json::json!({
            "id": "zooVOL1",
            "volumeInfo": {
                "title": "Zoo Book",
                "description": "<ul><li>A new preface</li><li>Maps</li></ul>"
            }
        }),
        None,
    );
    let metadata = GoogleBooksSource::new(http, None)
        .fetch(&by_title())
        .unwrap()
        .unwrap();
    assert_eq!(
        metadata.description.as_deref(),
        Some("A new preface<br/>Maps")
    );
}

#[test]
fn sec_the_large_covers_of_another_volume_are_left_out() {
    let http = google(
        serde_json::json!({
            "id": "zooVOL1",
            "volumeInfo": { "title": "Zoo Book", "imageLinks": { "thumbnail": "http://books.google.com/books/content?id=zooVOL1&zoom=1" } }
        }),
        Some(serde_json::json!({
            "id": "otherVOL9",
            "volumeInfo": { "imageLinks": { "extraLarge": "https://books.google.com/books/content?id=otherVOL9&zoom=3" } }
        })),
    );
    let metadata = GoogleBooksSource::new(http, None)
        .fetch(&by_title())
        .unwrap()
        .unwrap();
    assert_eq!(
        metadata.cover_urls,
        ["https://books.google.com/books/content?id=zooVOL1&zoom=1"]
    );
}

#[test]
fn sec_genres_of_google_books_are_few_and_each_has_a_letter() {
    let categories: Vec<String> = (0..300_000).map(|i| format!("Fiction {i}")).collect();
    let http = google(
        serde_json::json!({ "id": "zooVOL1", "volumeInfo": { "title": "Zoo Book", "categories": categories } }),
        None,
    );
    let sources: Vec<Arc<dyn MetadataSource>> =
        vec![Arc::new(GoogleBooksSource::new(http.clone(), None))];
    let (merged, _) = fetch_all(&sources, http.as_ref(), &by_title()).unwrap();
    assert_eq!(
        merged.genres,
        [
            "Fiction 0",
            "Fiction 1",
            "Fiction 2",
            "Fiction 3",
            "Fiction 4"
        ]
    );

    let long = format!("Fiction {}", "and more fiction ".repeat(1000));
    let http = google(
        serde_json::json!({ "id": "zooVOL1", "volumeInfo": { "title": "Zoo Book", "categories": [long, "   \u{300}   ", "Fiction"] } }),
        None,
    );
    let sources: Vec<Arc<dyn MetadataSource>> =
        vec![Arc::new(GoogleBooksSource::new(http.clone(), None))];
    let (merged, _) = fetch_all(&sources, http.as_ref(), &by_title()).unwrap();
    assert_eq!(merged.genres, ["Fiction"]);
}

#[test]
fn sec_the_cover_is_the_tallest_cover_that_decodes() {
    let mut false_header = jpeg(600, 900);
    let sof = false_header
        .windows(2)
        .position(|w| w == [0xFF, 0xC0])
        .expect("a baseline frame header");
    false_header[sof + 5..sof + 9].copy_from_slice(&[0x27, 0x10, 0x27, 0x10]);
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        SEARCH_URL,
        Response::ok(search(
            r#"{"key":"/works/OL1W","title":"Zoo Book","cover_edition_key":"OL1M"}"#,
        )),
    );
    http.on(
        Method::Get,
        "https://openlibrary.org/books/OL1M.json",
        Response::ok(GOOD_EDITION),
    );
    http.on(
        Method::Get,
        "https://covers.openlibrary.org/b/id/1001",
        Response::ok(false_header),
    );
    http.on(
        Method::Get,
        VOLUMES_URL,
        Response::ok(
            serde_json::json!({ "items": [{ "id": "zooVOL1", "volumeInfo": { "title": "Zoo Book", "imageLinks": {
                "thumbnail": "http://books.google.com/books/content?id=zooVOL1&zoom=1" } } }] })
            .to_string(),
        ),
    );
    let good = jpeg(800, 1200);
    http.on(
        Method::Get,
        "https://books.google.com/books/content?id=zooVOL1",
        Response::ok(good.clone()),
    );
    let sources: Vec<Arc<dyn MetadataSource>> = vec![
        Arc::new(OpenLibrarySource::new(http.clone())),
        Arc::new(GoogleBooksSource::new(http.clone(), None)),
    ];
    let (merged, _) = fetch_all(&sources, http.as_ref(), &by_title()).unwrap();
    let cover = merged.cover.expect("the Google Books cover");
    assert_eq!(cover.bytes, good);
    assert_eq!(merged.field_sources["cover"], "google");
}

#[test]
fn sec_a_description_of_megabytes_is_cut_to_the_bound_of_a_description() {
    use ryn_parse::markup::MAX_DESCRIPTION_BYTES;
    let lines: String = (0..60_000)
        .map(|i| format!("Line {i} of a description that goes on.\\n\\n"))
        .collect();
    let work = format!(
        r#"{{"key":"/works/OL1W","type":{{"key":"/type/work"}},"description":"{lines}","subjects":["Fiction"]}}"#
    );
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        SEARCH_URL,
        Response::ok(search(
            r#"{"key":"/works/OL1W","title":"Zoo Book","cover_edition_key":"OL1M"}"#,
        )),
    );
    http.on(
        Method::Get,
        "https://openlibrary.org/books/OL1M.json",
        Response::ok(GOOD_EDITION),
    );
    http.on(
        Method::Get,
        "https://openlibrary.org/works/OL1W.json",
        Response::ok(work),
    );
    let metadata = OpenLibrarySource::new(http.clone())
        .fetch(&by_title())
        .unwrap()
        .unwrap();
    let description = metadata.description.expect("the head of the description");
    assert!(
        description.len() <= MAX_DESCRIPTION_BYTES,
        "{}",
        description.len()
    );
    assert!(description.starts_with("<p>Line 0 of a description"));
    assert!(!description.contains("Line 59999 "));
    assert_eq!(metadata.page_count, Some(120));
    assert_eq!(metadata.genres, ["Fiction"]);

    let html: String = (0..60_000)
        .map(|i| format!("<p>Line {i} of a description that goes on.</p>"))
        .collect();
    let http = google(
        serde_json::json!({ "id": "zooVOL1", "volumeInfo": { "title": "Zoo Book", "description": html, "pageCount": 120 } }),
        None,
    );
    let metadata = GoogleBooksSource::new(http, None)
        .fetch(&by_title())
        .unwrap()
        .unwrap();
    let description = metadata.description.expect("the head of the description");
    assert!(
        description.len() <= MAX_DESCRIPTION_BYTES,
        "{}",
        description.len()
    );
    assert!(description.starts_with("<p>Line 0 of a description"));
    assert!(!description.contains("Line 59999 "));
    assert_eq!(metadata.page_count, Some(120));
}
