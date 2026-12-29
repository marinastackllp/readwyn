use std::sync::Arc;

use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{LookupQuery, MetadataError, MetadataSource, OpenLibrarySource};

const EDITION: &str = include_str!("../fixtures/openlibrary_edition.json");
const WORK: &str = include_str!("../fixtures/openlibrary_work.json");
const SEARCH: &str = include_str!("../fixtures/openlibrary_search.json");
const SEARCH_WORK_ONLY: &str = include_str!("../fixtures/openlibrary_search_work_only.json");

const ISBN_URL: &str = "https://openlibrary.org/isbn/9780441172719.json";
const EDITION_URL: &str = "https://openlibrary.org/books/OL22597282M.json";
const WORK_URL: &str = "https://openlibrary.org/works/OL893414W.json";
const SEARCH_URL: &str = "https://openlibrary.org/search.json?";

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

fn urls(http: &FakeHttp) -> Vec<String> {
    http.requests().into_iter().map(|r| r.url).collect()
}

fn source(http: &Arc<FakeHttp>) -> OpenLibrarySource {
    OpenLibrarySource::new(http.clone())
}

#[test]
fn id_and_name() {
    let source = OpenLibrarySource::new(Arc::new(FakeHttp::new()));
    assert_eq!(source.id(), "openlibrary");
    assert_eq!(source.name(), "Open Library");
}

#[test]
fn looks_up_the_edition_by_isbn_and_reads_its_work() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));

    let metadata = source(&http)
        .fetch(&query(
            "Dune",
            &["Frank Herbert"],
            &[("isbn", "9780441172719")],
        ))
        .unwrap()
        .unwrap();

    assert_eq!(urls(&http), [ISBN_URL, WORK_URL]);
    assert_eq!(metadata.source, "openlibrary");
    assert_eq!(metadata.identifiers["openlibrary"], "OL22597282M");
    assert_eq!(metadata.identifiers["isbn"], "9780441172719");
    assert_eq!(metadata.identifiers["goodreads"], "53732");
    assert!(!metadata.identifiers.contains_key("librarything"));
    assert_eq!(metadata.page_count, Some(535));
    assert_eq!(
        metadata.cover_urls,
        [
            "https://covers.openlibrary.org/b/id/15166231.jpg?default=false",
            "https://covers.openlibrary.org/b/id/15166231-L.jpg?default=false",
        ]
    );
}

#[test]
fn every_request_names_the_app() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));

    source(&http)
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap();

    for request in http.requests() {
        let agent = request.header_value("User-Agent").unwrap_or_default();
        assert!(agent.starts_with("Readwyn/"), "{agent}");
        assert!(agent.contains("https://readwyn.com"), "{agent}");
    }
}

#[test]
fn the_description_of_the_work_becomes_html_without_the_catalogue_notes() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));

    let metadata = source(&http)
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap()
        .unwrap();

    assert_eq!(
        metadata.description.as_deref(),
        Some(
            "<p>Set on the desert planet Arrakis, Dune is the story of Paul Atreides.</p>\
             <p>Spice &amp; sand &lt;the desert&gt;.<br />A second line.</p>"
        )
    );
}

#[test]
fn a_plain_string_description_is_read_too() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    let work = r#"{"key":"/works/OL893414W","description":"One line."}"#;
    http.on(Method::Get, WORK_URL, Response::ok(work));

    let metadata = source(&http)
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap()
        .unwrap();

    assert_eq!(metadata.description.as_deref(), Some("<p>One line.</p>"));
    assert!(metadata.genres.is_empty());
}

#[test]
fn a_markdown_description_keeps_only_its_words() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    let work = r#"{"key":"/works/OL893414W","description":{"type":"/type/text","value":"**Walden** is the account of *two years* in a cabin ([source][1]).\r\nSee [the society](https://example.org/walden) for more.\r\n\r\n5 * 3 * 2 stays, and so does a lone *.\r\n\r\n[1]: https://en.wikipedia.org/wiki/Walden"}}"#;
    http.on(Method::Get, WORK_URL, Response::ok(work));

    let metadata = source(&http)
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap()
        .unwrap();

    assert_eq!(
        metadata.description.as_deref(),
        Some(
            "<p>Walden is the account of two years in a cabin (source).<br />\
             See the society for more.</p>\
             <p>5 * 3 * 2 stays, and so does a lone *.</p>"
        )
    );
}

#[test]
fn a_description_keeps_the_asterisks_inside_and_after_its_words() {
    for (text, html) in [
        (
            "Not giving a F*ck is how to give a f*ck about less.",
            "Not giving a F*ck is how to give a f*ck about less.",
        ),
        (
            "F**k it, said the f**ked man.",
            "F**k it, said the f**ked man.",
        ),
        ("5*3*2 is 30.", "5*3*2 is 30."),
        ("No s***, and no b***.", "No s***, and no b***."),
        (
            "*Dune is f*cking great*, says **a critic**.",
            "Dune is f*cking great, says a critic.",
        ),
        ("***Dune*** and (*Emma*)", "Dune and (Emma)"),
    ] {
        let http = Arc::new(FakeHttp::new());
        http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
        let work = serde_json::json!({ "key": "/works/OL893414W", "description": text });
        http.on(Method::Get, WORK_URL, Response::ok(work.to_string()));

        let metadata = source(&http)
            .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
            .unwrap()
            .unwrap();

        assert_eq!(metadata.description, Some(format!("<p>{html}</p>")));
    }
}

#[test]
fn genres_are_the_subjects_of_the_work_without_catalogue_terms() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));

    let metadata = source(&http)
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap()
        .unwrap();

    assert_eq!(
        metadata.genres,
        [
            "Fiction",
            "Science fiction",
            "Ecology",
            "Fantasy fiction",
            "Politics"
        ]
    );
}

#[test]
fn a_subject_that_the_genre_table_does_not_know_is_no_genre() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    let work = r#"{"key":"/works/OL893414W","subjects":["Authors","Benefactors","Bildungsromans","Boys","Child and youth fiction","Fiction"]}"#;
    http.on(Method::Get, WORK_URL, Response::ok(work));

    let metadata = source(&http)
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap()
        .unwrap();

    assert_eq!(
        metadata.genres,
        ["Bildungsromans", "Child and youth fiction", "Fiction"]
    );
}

#[test]
fn an_edition_id_is_used_before_the_isbn() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, EDITION_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));

    let metadata = source(&http)
        .fetch(&query(
            "Dune",
            &[],
            &[("openlibrary", "OL22597282M"), ("isbn", "9780441172719")],
        ))
        .unwrap()
        .unwrap();

    assert_eq!(urls(&http), [EDITION_URL, WORK_URL]);
    assert_eq!(metadata.page_count, Some(535));
}

const REDIRECT: &str =
    r#"{"key":"/books/OL1M","type":{"key":"/type/redirect"},"location":"/books/OL22597282M"}"#;

#[test]
fn a_merged_or_deleted_edition_id_goes_on_with_the_isbn() {
    for merged in [true, false] {
        let http = Arc::new(FakeHttp::new());
        if merged {
            let url = "https://openlibrary.org/books/OL1M.json";
            http.on(Method::Get, url, Response::ok(REDIRECT));
        }
        http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
        http.on(Method::Get, WORK_URL, Response::ok(WORK));

        let metadata = source(&http)
            .fetch(&query(
                "Dune",
                &[],
                &[("openlibrary", "OL1M"), ("isbn", "9780441172719")],
            ))
            .unwrap()
            .unwrap_or_default();

        assert_eq!(metadata.page_count, Some(535), "merged: {merged}");
        assert!(metadata.description.is_some(), "merged: {merged}");
        assert_eq!(metadata.identifiers["openlibrary"], "OL22597282M");
    }
}

#[test]
fn a_deleted_edition_id_without_an_isbn_goes_on_with_the_title() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, SEARCH_URL, Response::ok(SEARCH));
    http.on(Method::Get, EDITION_URL, Response::ok(EDITION));

    let metadata = source(&http)
        .fetch(&query("Dune", &[], &[("openlibrary", "OL1M")]))
        .unwrap()
        .unwrap_or_default();

    assert_eq!(metadata.page_count, Some(535));
}

#[test]
fn a_server_error_for_the_edition_id_is_an_error() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, EDITION_URL, Response::new(503, "busy"));
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));
    let result = source(&http).fetch(&query(
        "Dune",
        &[],
        &[("openlibrary", "OL22597282M"), ("isbn", "9780441172719")],
    ));
    assert!(
        matches!(result, Err(MetadataError::Status(503))),
        "{result:?}"
    );
}

#[test]
fn a_search_result_with_a_merged_edition_gives_the_cover_of_the_result() {
    let http = Arc::new(FakeHttp::new());
    let search = r#"{"docs":[{"key":"/works/OL893414W","title":"Dune","cover_edition_key":"OL1M","cover_i":11481354}]}"#;
    http.on(Method::Get, SEARCH_URL, Response::ok(search));
    let url = "https://openlibrary.org/books/OL1M.json";
    http.on(Method::Get, url, Response::ok(REDIRECT));

    let metadata = source(&http)
        .fetch(&query("Dune", &[], &[]))
        .unwrap()
        .unwrap();

    assert!(!metadata.identifiers.contains_key("openlibrary"));
    assert_eq!(
        metadata.cover_urls.first().map(String::as_str),
        Some("https://covers.openlibrary.org/b/id/11481354.jpg?default=false")
    );
}

#[test]
fn an_unknown_isbn_is_no_book() {
    let http = Arc::new(FakeHttp::new());
    let result = source(&http)
        .fetch(&query(
            "Dune",
            &["Frank Herbert"],
            &[("isbn", "9780141439549")],
        ))
        .unwrap();
    assert_eq!(result, None);
    assert_eq!(
        urls(&http),
        ["https://openlibrary.org/isbn/9780141439549.json"]
    );
}

#[test]
fn a_missing_work_keeps_the_values_of_the_edition() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok(EDITION));

    let metadata = source(&http)
        .fetch(&query("Dune", &[], &[("isbn", "9780441172719")]))
        .unwrap()
        .unwrap();

    assert_eq!(metadata.page_count, Some(535));
    assert_eq!(metadata.description, None);
    assert!(metadata.genres.is_empty());
}

#[test]
fn a_title_search_takes_the_first_result_with_the_same_title() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, SEARCH_URL, Response::ok(SEARCH));
    http.on(Method::Get, EDITION_URL, Response::ok(EDITION));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));

    let metadata = source(&http)
        .fetch(&query("  Dune ", &["", "Frank Herbert"], &[]))
        .unwrap()
        .unwrap();

    let urls = urls(&http);
    assert_eq!(urls.len(), 3, "{urls:?}");
    assert!(urls[0].starts_with(SEARCH_URL), "{urls:?}");
    assert!(urls[0].contains("title=Dune"), "{urls:?}");
    assert!(urls[0].contains("author=Frank%20Herbert"), "{urls:?}");
    assert_eq!(urls[1..], [EDITION_URL, WORK_URL]);
    assert_eq!(metadata.identifiers["openlibrary"], "OL22597282M");
    assert_eq!(metadata.page_count, Some(535));
}

#[test]
fn a_search_result_without_an_edition_gives_the_work_and_its_cover() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, SEARCH_URL, Response::ok(SEARCH_WORK_ONLY));
    http.on(Method::Get, WORK_URL, Response::ok(WORK));

    let metadata = source(&http)
        .fetch(&query("Dune", &["Frank Herbert"], &[]))
        .unwrap()
        .unwrap();

    assert_eq!(urls(&http)[1..], [WORK_URL]);
    assert!(!metadata.identifiers.contains_key("openlibrary"));
    assert!(!metadata.identifiers.contains_key("isbn"));
    assert_eq!(metadata.page_count, None);
    assert!(metadata.description.is_some());
    assert_eq!(
        metadata.cover_urls,
        [
            "https://covers.openlibrary.org/b/id/11481354.jpg?default=false",
            "https://covers.openlibrary.org/b/id/11481354-L.jpg?default=false",
        ]
    );
}

#[test]
fn a_search_without_the_same_title_is_no_book() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, SEARCH_URL, Response::ok(SEARCH));

    let result = source(&http)
        .fetch(&query("Children of Dune", &[], &[]))
        .unwrap();

    assert_eq!(result, None);
    assert_eq!(urls(&http).len(), 1);
}

#[test]
fn a_title_search_takes_the_title_in_another_typographic_form() {
    for (stored, listed) in [
        ("The Handmaid\u{2019}s Tale", "The Handmaid's Tale"),
        ("The \u{201C}Good\u{201D} War", "The \"Good\" War"),
        ("Europe 1914\u{2013}1918", "Europe 1914-1918"),
        ("Les Mise\u{301}rables", "Les Mis\u{e9}rables"),
    ] {
        let http = Arc::new(FakeHttp::new());
        let search = serde_json::json!({ "docs": [
            { "key": "/works/OL893415W", "title": listed, "cover_edition_key": "OL22597282M" }
        ] });
        http.on(Method::Get, SEARCH_URL, Response::ok(search.to_string()));
        http.on(Method::Get, EDITION_URL, Response::ok(EDITION));

        let metadata = source(&http).fetch(&query(stored, &[], &[])).unwrap();

        let id = metadata.and_then(|m| m.identifiers.get("openlibrary").cloned());
        assert_eq!(id.as_deref(), Some("OL22597282M"), "{stored}");
    }
}

#[test]
fn a_title_search_does_not_take_another_volume_in_full_width_parentheses() {
    let http = Arc::new(FakeHttp::new());
    let search = r#"{"docs":[
        {"key":"/works/OL1W","title":"ノルウェイの森（上）","cover_edition_key":"OL1M"},
        {"key":"/works/OL893415W","title":"ノルウェイの森（下）","cover_edition_key":"OL22597282M"}
    ]}"#;
    http.on(Method::Get, SEARCH_URL, Response::ok(search));
    http.on(Method::Get, EDITION_URL, Response::ok(EDITION));

    let metadata = source(&http)
        .fetch(&query("ノルウェイの森（下）", &[], &[]))
        .unwrap()
        .unwrap();

    assert_eq!(metadata.identifiers["openlibrary"], "OL22597282M");
}

#[test]
fn no_isbn_and_no_title_sends_nothing() {
    let http = Arc::new(FakeHttp::new());
    assert_eq!(source(&http).fetch(&query(" ", &[], &[])).unwrap(), None);
    assert!(http.requests().is_empty());
}

#[test]
fn a_server_error_is_an_error() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::new(503, "busy"));
    let result = source(&http).fetch(&query("Dune", &[], &[("isbn", "9780441172719")]));
    assert!(
        matches!(result, Err(MetadataError::Status(503))),
        "{result:?}"
    );
}

#[test]
fn a_body_that_is_not_json_is_a_parse_error() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, ISBN_URL, Response::ok("not json"));
    let result = source(&http).fetch(&query("Dune", &[], &[("isbn", "9780441172719")]));
    assert!(matches!(result, Err(MetadataError::Parse(_))), "{result:?}");
}
