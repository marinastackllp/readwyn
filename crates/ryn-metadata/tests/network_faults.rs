//! A fault of the network during a metadata fetch: the error keeps its kind, a web page of
//! a portal is the fault `Portal` and not a parse error, and a fault of one source fails
//! the whole fetch (`docs/storage.md`, "Faults of the computer", promises 1 and 3).

use std::sync::Arc;

use ryn_http::{FakeHttp, HttpError, Method, Response};
use ryn_metadata::{
    GoogleBooksSource, LookupQuery, MetadataError, MetadataSource, NetFault, OpenLibrarySource,
    download_cover, fetch_all,
};

const EDITION: &str = include_str!("fixtures/openlibrary_edition.json");
const WORK: &str = include_str!("fixtures/openlibrary_work.json");
const VOLUMES: &str = include_str!("fixtures/google_volumes.json");

const ISBN_URL: &str = "https://openlibrary.org/isbn/9780441172719.json";
const WORK_URL: &str = "https://openlibrary.org/works/OL893414W.json";
const VOLUMES_URL: &str = "https://www.googleapis.com/books/v1/volumes?q=";
const VOLUME_URL: &str = "https://www.googleapis.com/books/v1/volumes/B1hSG45JCX4C";
const GOOGLE: &str = "https://www.googleapis.com/";
const OPEN_LIBRARY_COVERS: &str = "https://covers.openlibrary.org/";
const OPEN_LIBRARY_COVER: &str = "https://covers.openlibrary.org/b/id/15166231-L.jpg";
const GOOGLE_COVER: &str = "https://books.google.com/books/content?id=B1hSG45JCX4C";

const PORTAL: &str = "<!DOCTYPE html><html><head><title>Sign in to the network</title></head>\
<body><h1>Welcome to the free Wi-Fi</h1><form><input name=\"room\"></form></body></html>";

fn sources(http: &Arc<FakeHttp>) -> Vec<Arc<dyn MetadataSource>> {
    vec![
        Arc::new(OpenLibrarySource::new(http.clone())),
        Arc::new(GoogleBooksSource::new(http.clone(), None)),
    ]
}

fn open_library(http: &FakeHttp) {
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));
}

fn dune_by_isbn() -> LookupQuery {
    LookupQuery {
        title: "Dune".into(),
        authors: vec!["Frank Herbert".into()],
        identifiers: [("isbn".to_owned(), "9780441172719".to_owned())].into(),
    }
}

fn jpeg(top: [u8; 3]) -> Vec<u8> {
    ryn_fixtures::books::cover_jpeg(top, [10, 10, 10])
}

fn fault_of<T: std::fmt::Debug>(result: Result<T, MetadataError>) -> Option<NetFault> {
    match result {
        Err(error) => error.net_fault(),
        Ok(value) => panic!("the fetch must fail, it gave {value:?}"),
    }
}

#[test]
fn a_web_page_from_open_library_is_a_portal() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(PORTAL));
    let result = OpenLibrarySource::new(http).fetch(&dune_by_isbn());
    assert_eq!(fault_of(result), Some(NetFault::Portal));
}

#[test]
fn a_web_page_from_google_books_is_a_portal() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, VOLUMES_URL, Response::ok(PORTAL));
    let result = GoogleBooksSource::new(http, None).fetch(&dune_by_isbn());
    assert_eq!(fault_of(result), Some(NetFault::Portal));
}

#[test]
fn status_511_is_a_portal() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::new(511, "sign in"));
    let result = OpenLibrarySource::new(http).fetch(&dune_by_isbn());
    assert_eq!(fault_of(result), Some(NetFault::Portal));
}

#[test]
fn a_web_page_instead_of_a_cover_is_a_portal() {
    let http = FakeHttp::new();
    let page = PORTAL.repeat(20);
    http.on(Method::Get, OPEN_LIBRARY_COVER, Response::ok(page));
    let result = download_cover(&http, OPEN_LIBRARY_COVER);
    assert_eq!(fault_of(result), Some(NetFault::Portal));
}

#[test]
fn a_dropped_request_keeps_its_kind_and_says_network_error_once() {
    let http = Arc::new(FakeHttp::new());
    let words = "io: Connection reset by peer (os error 104)";
    let lost = HttpError::net(NetFault::Lost, words);
    http.fail(Method::Get, ISBN_URL, lost);
    let error = OpenLibrarySource::new(http)
        .fetch(&dune_by_isbn())
        .expect_err("the request failed");
    assert_eq!(error.net_fault(), Some(NetFault::Lost));
    assert_eq!(error.to_string(), format!("network error: {words}"));
}

#[test]
fn a_fault_of_the_second_source_fails_the_whole_fetch() {
    let http = Arc::new(FakeHttp::new());
    open_library(&http);
    let cover = jpeg([200, 0, 0]);
    http.on(Method::Get, OPEN_LIBRARY_COVER, Response::ok(cover));
    http.fail(
        Method::Get,
        GOOGLE,
        HttpError::net(NetFault::Lost, "Connection reset by peer"),
    );
    let result = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn());
    assert_eq!(fault_of(result), Some(NetFault::Lost));
}

#[test]
fn a_fault_of_the_first_source_ends_the_fetch_with_its_kind() {
    let http = Arc::new(FakeHttp::new());
    http.fail(
        Method::Get,
        ISBN_URL,
        HttpError::net(NetFault::NoName, "failed to lookup address information"),
    );
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
    let result = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn());
    assert_eq!(fault_of(result), Some(NetFault::NoName));
    assert!(
        http.requests_to(Method::Get, "googleapis").is_empty(),
        "the fetch must not ask the next source after a fault of the network"
    );
}

#[test]
fn a_fault_of_a_cover_fails_the_whole_fetch() {
    let http = Arc::new(FakeHttp::new());
    open_library(&http);
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
    http.on(Method::Get, GOOGLE_COVER, Response::ok(jpeg([0, 200, 0])));
    http.fail(
        Method::Get,
        OPEN_LIBRARY_COVERS,
        HttpError::net(NetFault::Slow, "timeout: global"),
    );
    let result = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn());
    assert_eq!(fault_of(result), Some(NetFault::Slow));
}

#[test]
fn a_fault_of_the_volume_request_of_google_books_fails_the_source() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
    http.fail(
        Method::Get,
        VOLUME_URL,
        HttpError::net(NetFault::Lost, "Connection reset by peer"),
    );
    let result = GoogleBooksSource::new(http, None).fetch(&dune_by_isbn());
    assert_eq!(fault_of(result), Some(NetFault::Lost));
}

#[test]
fn a_failure_that_is_no_fault_of_the_network_still_skips_the_source() {
    let http = Arc::new(FakeHttp::new());
    http.fail(
        Method::Get,
        ISBN_URL,
        HttpError::Transport("configured for https only".into()),
    );
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
    http.on(Method::Get, GOOGLE_COVER, Response::ok(jpeg([0, 200, 0])));
    let (merged, errors) = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn())
        .expect("the other source answers");
    assert_eq!(merged.sources_used, ["google"]);
    assert_eq!(errors.len(), 1, "{errors:?}");
    let error = &errors[0];
    assert!(
        error.starts_with("Open Library: network error: "),
        "{error}"
    );
    assert!(!error.contains("error: network error"), "{error}");
}

#[test]
fn a_fault_of_the_work_request_of_open_library_fails_the_source() {
    // The work only adds the description and the genres: a work that does not answer
    // leaves them out, but a fault of the network ends the fetch, so that the book never
    // takes the values of only one source.
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    http.fail(
        Method::Get,
        WORK_URL,
        HttpError::net(NetFault::Lost, "Connection reset by peer"),
    );
    let result = OpenLibrarySource::new(http).fetch(&dune_by_isbn());
    assert_eq!(fault_of(result), Some(NetFault::Lost));
}
