use std::collections::BTreeMap;
use std::sync::Arc;

use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{GoogleBooksSource, LookupQuery, MetadataError, MetadataSource};

const VOLUMES: &str = include_str!("fixtures/google_volumes.json");
const VOLUMES_EMPTY: &str = include_str!("fixtures/google_volumes_empty.json");

const VOLUMES_URL: &str = "https://www.googleapis.com/books/v1/volumes?q=";

fn query(title: &str, authors: &[&str], identifiers: &[(&str, &str)]) -> LookupQuery {
    LookupQuery {
        title: title.to_owned(),
        authors: authors.iter().map(|a| a.to_string()).collect(),
        identifiers: identifiers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}

/// The URLs of the searches. After a search, the source also asks for the volume that it
/// found.
fn urls(http: &FakeHttp) -> Vec<String> {
    http.requests()
        .into_iter()
        .map(|r| r.url)
        .filter(|url| url.starts_with(VOLUMES_URL))
        .collect()
}

fn fake(body: &str) -> Arc<FakeHttp> {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, VOLUMES_URL, Response::ok(body));
    http
}

#[test]
fn id_and_name() {
    let source = GoogleBooksSource::new(Arc::new(FakeHttp::new()), None);
    assert_eq!(source.id(), "google");
    assert_eq!(source.name(), "Google Books");
}

#[test]
fn looks_up_by_isbn() {
    let http = fake(VOLUMES);

    let metadata = GoogleBooksSource::new(http.clone(), None)
        .fetch(&query(
            "Dune",
            &["Frank Herbert"],
            &[("isbn", "9780441172719")],
        ))
        .unwrap()
        .unwrap();

    assert_eq!(urls(&http), [format!("{VOLUMES_URL}isbn:9780441172719")]);
    assert_eq!(metadata.source, "google");
    assert_eq!(
        metadata.description.as_deref(),
        Some("Before The Matrix, before Star Wars, there was Dune.")
    );
    assert_eq!(metadata.page_count, Some(604));
    // "Fiction / Science Fiction / General" is split. Duplicates and "General" are dropped.
    assert_eq!(metadata.genres, ["Fiction", "Science Fiction", "Classics"]);
    // http becomes https, and edge=curl is removed. zoom=1 stays.
    assert_eq!(
        metadata.cover_urls,
        [
            "https://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1\
             &zoom=1&source=gbs_api"
        ]
    );
    let expected: BTreeMap<String, String> = [
        ("google".to_owned(), "B1hSG45JCX4C".to_owned()),
        ("isbn".to_owned(), "9780441172719".to_owned()),
    ]
    .into();
    assert_eq!(metadata.identifiers, expected);
}

#[test]
fn looks_up_by_title_and_first_author() {
    let http = fake(&VOLUMES.replace(r#""title": "Dune","#, r#""title": "Dune: Deluxe Edition","#));

    let metadata = GoogleBooksSource::new(http.clone(), None)
        .fetch(&query(
            "Dune: Deluxe Edition",
            &["Frank Herbert", "Someone Else"],
            &[],
        ))
        .unwrap()
        .unwrap();

    assert_eq!(
        urls(&http),
        [format!(
            "{VOLUMES_URL}intitle:Dune%3A%20Deluxe%20Edition+inauthor:Frank%20Herbert"
        )]
    );
    assert_eq!(metadata.identifiers["google"], "B1hSG45JCX4C");
}

#[test]
fn looks_up_by_title_without_author() {
    let http = fake(VOLUMES);
    GoogleBooksSource::new(http.clone(), None)
        .fetch(&query("Dune", &[], &[]))
        .unwrap()
        .unwrap();
    assert_eq!(urls(&http), [format!("{VOLUMES_URL}intitle:Dune")]);
}

/// The ID of the volume that a search by the title `title` takes from `volumes`, each an ID,
/// a title, and a subtitle.
fn found_by_title(title: &str, volumes: &[(&str, &str, Option<&str>)]) -> Option<String> {
    let items: Vec<serde_json::Value> = volumes
        .iter()
        .map(|(id, title, subtitle)| {
            serde_json::json!({ "id": id, "volumeInfo": {
                "title": title, "subtitle": subtitle, "description": format!("About {title}.")
            } })
        })
        .collect();
    let http = fake(&serde_json::json!({ "items": items }).to_string());
    GoogleBooksSource::new(http, None)
        .fetch(&query(title, &["Frank Herbert"], &[]))
        .unwrap()
        .map(|metadata| metadata.identifiers["google"].clone())
}

#[test]
fn a_title_search_takes_the_first_volume_with_the_same_title() {
    let messiah = ("MESSIAH", "Dune Messiah", None);
    let dune = ("DUNE", "Dune", None);
    assert_eq!(
        found_by_title("Dune", &[messiah, dune]).as_deref(),
        Some("DUNE")
    );
    assert_eq!(
        found_by_title("dune (Dune Chronicles, #1)", &[messiah, dune]).as_deref(),
        Some("DUNE")
    );
}

#[test]
fn a_title_search_without_the_same_title_is_no_book() {
    let messiah = ("MESSIAH", "Dune Messiah", None);
    assert_eq!(found_by_title("Dune", &[messiah]), None);
}

#[test]
fn a_title_search_reads_the_subtitle_of_the_volume() {
    let other = ("OTHER", "Dune", Some("The Graphic Novel"));
    let deluxe = ("DELUXE", "Dune", Some("Deluxe Edition"));
    assert_eq!(
        found_by_title("Dune: Deluxe Edition", &[other, deluxe]).as_deref(),
        Some("DELUXE")
    );
}

#[test]
fn appends_the_api_key_only_when_set() {
    let http = fake(VOLUMES);
    GoogleBooksSource::new(http.clone(), Some("test-key".into()))
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap();
    GoogleBooksSource::new(http.clone(), Some("  ".into()))
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap();
    assert_eq!(
        urls(&http),
        [
            format!("{VOLUMES_URL}isbn:9780441172719&key=test-key"),
            format!("{VOLUMES_URL}isbn:9780441172719"),
        ]
    );
}

#[test]
fn falls_back_to_small_thumbnail_and_isbn_10() {
    let body = VOLUMES
        .replace(r#""thumbnail""#, r#""largeish""#)
        .replace("ISBN_13", "OTHER");
    let http = fake(&body);

    let metadata = GoogleBooksSource::new(http, None)
        .fetch(&query("Dune", &[], &[]))
        .unwrap()
        .unwrap();

    assert_eq!(
        metadata.cover_urls,
        [
            "https://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1\
             &zoom=5&source=gbs_api"
        ]
    );
    assert_eq!(metadata.identifiers["isbn"], "0441172717");
}

#[test]
fn no_results_is_none() {
    let http = fake(VOLUMES_EMPTY);
    let found = GoogleBooksSource::new(http, None)
        .fetch(&query("Nothing", &[], &[]))
        .unwrap();
    assert_eq!(found, None);
}

#[test]
fn empty_query_sends_nothing() {
    let http = Arc::new(FakeHttp::new());
    let found = GoogleBooksSource::new(http.clone(), None)
        .fetch(&query("", &["Frank Herbert"], &[]))
        .unwrap();
    assert_eq!(found, None);
    assert!(http.requests().is_empty());
}

#[test]
fn not_found_is_none() {
    // FakeHttp answers 404 when no route matches.
    let http = Arc::new(FakeHttp::new());
    let found = GoogleBooksSource::new(http, None)
        .fetch(&query("Dune", &[], &[]))
        .unwrap();
    assert_eq!(found, None);
}

#[test]
fn server_error_is_a_status_error() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, VOLUMES_URL, Response::new(500, "oops"));
    let result = GoogleBooksSource::new(http, None).fetch(&query("Dune", &[], &[]));
    assert!(matches!(result, Err(MetadataError::Status(500))));
}

#[test]
fn invalid_json_is_a_parse_error() {
    let http = fake("not json");
    let result = GoogleBooksSource::new(http, None).fetch(&query("Dune", &[], &[]));
    assert!(matches!(result, Err(MetadataError::Parse(_))));
}

const VOLUME_URL: &str = "https://www.googleapis.com/books/v1/volumes/B1hSG45JCX4C";

/// The answer of the request for one volume: its image links, with `large` and
/// `extraLarge`, which a search does not give.
const VOLUME: &str = r#"{
  "id": "B1hSG45JCX4C",
  "volumeInfo": {
    "title": "Dune",
    "imageLinks": {
      "smallThumbnail": "http://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1&zoom=5&edge=curl&source=gbs_api",
      "thumbnail": "http://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1&zoom=1&edge=curl&source=gbs_api",
      "large": "http://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1&zoom=4&edge=curl&source=gbs_api",
      "extraLarge": "http://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1&zoom=6&edge=curl&source=gbs_api"
    }
  }
}"#;

#[test]
fn asks_for_the_volume_for_its_large_covers() {
    let http = fake(VOLUMES);
    http.on(Method::Get, VOLUME_URL, Response::ok(VOLUME));

    let metadata = GoogleBooksSource::new(http.clone(), None)
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap()
        .unwrap();

    let all: Vec<String> = http.requests().into_iter().map(|r| r.url).collect();
    assert_eq!(
        all,
        [
            format!("{VOLUMES_URL}isbn:9780441172719"),
            VOLUME_URL.to_owned()
        ]
    );
    // The largest first; each next one is the fallback if the one before does not
    // download.
    let link = |zoom: u8| {
        format!(
            "https://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1\
             &zoom={zoom}&source=gbs_api"
        )
    };
    assert_eq!(metadata.cover_urls, [link(6), link(4), link(1)]);
    assert_eq!(metadata.page_count, Some(604));
}

#[test]
fn the_volume_request_carries_the_key() {
    let http = fake(VOLUMES);
    GoogleBooksSource::new(http.clone(), Some("test-key".into()))
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap();
    assert_eq!(
        http.requests_to(Method::Get, VOLUME_URL)[0].url,
        format!("{VOLUME_URL}?key=test-key")
    );
}

#[test]
fn a_failing_volume_request_keeps_the_cover_of_the_search() {
    // Without a key, the shared quota of Google Books can be used up.
    for status in [429, 500, 404] {
        let http = fake(VOLUMES);
        http.on(Method::Get, VOLUME_URL, Response::new(status, "no"));

        let metadata = GoogleBooksSource::new(http, None)
            .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
            .unwrap()
            .unwrap();

        assert_eq!(
            metadata.cover_urls,
            [
                "https://books.google.com/books/content?id=B1hSG45JCX4C&printsec=frontcover&img=1\
                 &zoom=1&source=gbs_api"
            ],
            "{status}"
        );
    }
}

/// A search for a taller cover settles a finding only if every source answered in full:
/// the source reports a failing volume request, and a volume that it does not have
/// (404) is no failure.
#[test]
fn a_failing_volume_request_is_reported_as_a_cover_error() {
    for (status, error) in [(429, true), (500, true), (404, false)] {
        let http = fake(VOLUMES);
        http.on(Method::Get, VOLUME_URL, Response::new(status, "no"));

        let metadata = GoogleBooksSource::new(http, None)
            .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
            .unwrap()
            .unwrap();

        assert_eq!(metadata.cover_error.is_some(), error, "{status}");
        if error {
            let text = metadata.cover_error.unwrap().to_string();
            assert!(text.contains(&status.to_string()), "{text}");
        }
    }
    let http = fake(VOLUMES);
    http.on(Method::Get, VOLUME_URL, Response::ok(VOLUME));
    let metadata = GoogleBooksSource::new(http, None)
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap()
        .unwrap();
    assert_eq!(metadata.cover_error, None);
}
