use std::sync::Arc;

use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{
    GoogleBooksSource, LookupQuery, MetadataError, MetadataSource, OpenLibrarySource, fetch_all,
};

const EDITION: &str = include_str!("fixtures/openlibrary_edition.json");
const WORK: &str = include_str!("fixtures/openlibrary_work.json");
const SEARCH: &str = include_str!("fixtures/openlibrary_search.json");
const VOLUMES: &str = include_str!("fixtures/google_volumes.json");

const ISBN_URL: &str = "https://openlibrary.org/isbn/9780441172719.json";
const EDITION_URL: &str = "https://openlibrary.org/books/OL22597282M.json";
const WORK_URL: &str = "https://openlibrary.org/works/OL893414W.json";
const SEARCH_URL: &str = "https://openlibrary.org/search.json?";
const VOLUMES_URL: &str = "https://www.googleapis.com/books/v1/volumes?q=";
const OPEN_LIBRARY_COVER: &str = "https://covers.openlibrary.org/b/id/15166231-L.jpg";
const GOOGLE_COVER: &str = "https://books.google.com/books/content?id=B1hSG45JCX4C";

fn sources(http: &Arc<FakeHttp>) -> Vec<Arc<dyn MetadataSource>> {
    vec![
        Arc::new(OpenLibrarySource::new(http.clone())),
        Arc::new(GoogleBooksSource::new(http.clone(), None)),
    ]
}

fn open_library(http: &FakeHttp, edition: &str) {
    http.on(Method::Get, ISBN_URL, Response::ok(edition.to_owned()));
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

#[test]
fn open_library_wins_for_description_genres_and_cover() {
    let http = Arc::new(FakeHttp::new());
    open_library(&http, EDITION);
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
    let open_library_jpeg = jpeg([200, 0, 0]);
    http.on(
        Method::Get,
        OPEN_LIBRARY_COVER,
        Response::ok(open_library_jpeg.clone()),
    );
    http.on(Method::Get, GOOGLE_COVER, Response::ok(jpeg([0, 200, 0])));

    let (merged, errors) = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn()).unwrap();

    assert!(errors.is_empty(), "{errors:?}");
    assert!(
        merged
            .description
            .unwrap()
            .starts_with("<p>Set on the desert")
    );
    assert_eq!(merged.page_count, Some(535));
    assert_eq!(
        merged.genres,
        [
            "Fiction",
            "Science fiction",
            "Ecology",
            "Fantasy fiction",
            "Politics"
        ]
    );
    let cover = merged.cover.unwrap();
    assert_eq!(cover.extension, "jpg");
    assert_eq!(cover.bytes, open_library_jpeg);
    assert_eq!(merged.identifiers["openlibrary"], "OL22597282M");
    // The work of the edition: two editions of one work are one book (Library health).
    assert!(merged.identifiers["openlibrary_work"].starts_with("OL"));
    assert!(merged.identifiers["openlibrary_work"].ends_with('W'));
    assert_eq!(merged.identifiers["goodreads"], "53732");
    assert_eq!(merged.identifiers["isbn"], "9780441172719");
    assert_eq!(merged.identifiers["google"], "B1hSG45JCX4C");
    assert_eq!(merged.sources_used, ["openlibrary", "google"]);
    let source = |field: &str| merged.field_sources.get(field).map(String::as_str);
    assert_eq!(source("description"), Some("openlibrary"));
    assert_eq!(source("pages"), Some("openlibrary"));
    assert_eq!(source("genres"), Some("openlibrary"));
    assert_eq!(source("cover"), Some("openlibrary"));
    assert_eq!(source("isbn identifier"), Some("openlibrary"));
    assert_eq!(source("google identifier"), Some("google"));
    // The cover of each source is downloaded; of two covers of the same height, the
    // cover of the first source wins.
    assert_eq!(http.requests_to(Method::Get, GOOGLE_COVER).len(), 1);
}

#[test]
fn google_fills_the_page_count_that_open_library_lacks() {
    let http = Arc::new(FakeHttp::new());
    open_library(
        &http,
        &EDITION.replace(r#""number_of_pages": 535"#, r#""number_of_pages": null"#),
    );
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
    http.on(
        Method::Get,
        OPEN_LIBRARY_COVER,
        Response::ok(jpeg([200, 0, 0])),
    );

    let (merged, _) = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn()).unwrap();

    assert_eq!(merged.page_count, Some(604));
    assert_eq!(merged.field_sources["pages"], "google");
    assert_eq!(merged.field_sources["description"], "openlibrary");
    assert!(
        merged
            .description
            .unwrap()
            .starts_with("<p>Set on the desert")
    );
}

#[test]
fn a_failing_source_is_skipped_and_its_error_recorded() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::new(500, "oops"));
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
    let google_jpeg = jpeg([0, 200, 0]);
    http.on(Method::Get, GOOGLE_COVER, Response::ok(google_jpeg.clone()));

    let (merged, errors) = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn()).unwrap();

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("Open Library"), "{errors:?}");
    assert!(errors[0].contains("500"), "{errors:?}");
    assert_eq!(
        merged.description.as_deref(),
        Some("Before The Matrix, before Star Wars, there was Dune.")
    );
    assert_eq!(merged.genres, ["Fiction", "Science Fiction", "Classics"]);
    assert_eq!(merged.cover.unwrap().bytes, google_jpeg);
    assert_eq!(merged.sources_used, ["google"]);
}

#[test]
fn all_sources_failing_is_an_error() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::new(500, "oops"));
    http.on(Method::Get, VOLUMES_URL, Response::new(503, "busy"));

    let result = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn());

    assert!(matches!(result, Err(MetadataError::Status(500))));
}

#[test]
fn no_source_knowing_the_book_is_an_empty_result() {
    let http = Arc::new(FakeHttp::new());
    // No routes: every request gets 404.
    let (merged, errors) = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn()).unwrap();
    assert!(errors.is_empty());
    assert_eq!(merged.description, None);
    assert_eq!(merged.cover, None);
    assert!(merged.sources_used.is_empty());
}

#[test]
fn a_tiny_cover_is_rejected_and_the_next_cover_is_used() {
    let http = Arc::new(FakeHttp::new());
    open_library(&http, EDITION);
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
    http.on(
        Method::Get,
        OPEN_LIBRARY_COVER,
        Response::ok(b"GIF89a tiny".to_vec()),
    );
    let google_jpeg = jpeg([0, 200, 0]);
    http.on(Method::Get, GOOGLE_COVER, Response::ok(google_jpeg.clone()));

    let (merged, errors) = fetch_all(&sources(&http), http.as_ref(), &dune_by_isbn()).unwrap();

    assert_eq!(merged.cover.unwrap().bytes, google_jpeg);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("cover"), "{errors:?}");
    assert!(
        merged
            .description
            .unwrap()
            .starts_with("<p>Set on the desert")
    );
}

#[test]
fn later_sources_get_the_identifiers_that_earlier_sources_found() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, SEARCH_URL, Response::ok(SEARCH));
    http.on(Method::Get, EDITION_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));
    http.on(Method::Get, VOLUMES_URL, Response::ok(VOLUMES));
    let query = LookupQuery {
        title: "Dune".into(),
        authors: vec!["Frank Herbert".into()],
        ..LookupQuery::default()
    };

    let (merged, _) = fetch_all(&sources(&http), http.as_ref(), &query).unwrap();

    // Open Library found the ISBN, so Google Books searches by ISBN, not by title.
    let google = http.requests_to(Method::Get, VOLUMES_URL);
    assert_eq!(google.len(), 1);
    assert_eq!(google[0].url, format!("{VOLUMES_URL}isbn:9780441172719"));
    assert_eq!(merged.identifiers["isbn"], "9780441172719");
}
