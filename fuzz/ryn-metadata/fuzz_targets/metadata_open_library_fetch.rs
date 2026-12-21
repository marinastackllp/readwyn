#![no_main]

use std::collections::BTreeMap;
use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{LookupQuery, MetadataSource, OpenLibrarySource};

// Input: the bodies of the Open Library responses. The byte 0xFF (never valid in UTF-8,
// so never in JSON) separates them: the first part answers the search, the second the
// edition (by ISBN and by edition ID), the third the work. A missing part is the first
// part. An input without 0xFF, for example a real response, answers every request.
// The target looks a book up once by its ISBN and once by its title and author.
fuzz_target!(|data: &[u8]| {
    let parts: Vec<&[u8]> = data.split(|&b| b == 0xFF).collect();
    let part = |i: usize| parts.get(i).copied().unwrap_or(parts[0]).to_vec();

    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        "https://openlibrary.org/search.json",
        Response::ok(part(0)),
    );
    http.on(
        Method::Get,
        "https://openlibrary.org/isbn/",
        Response::ok(part(1)),
    );
    http.on(
        Method::Get,
        "https://openlibrary.org/books/",
        Response::ok(part(1)),
    );
    http.on(
        Method::Get,
        "https://openlibrary.org/works/",
        Response::ok(part(2)),
    );
    let source = OpenLibrarySource::new(http);

    let mut identifiers = BTreeMap::new();
    identifiers.insert("isbn".to_owned(), "9780441172719".to_owned());
    let by_isbn = LookupQuery {
        title: "Dune".to_owned(),
        authors: vec!["Frank Herbert".to_owned()],
        identifiers,
    };
    let _ = source.fetch(&by_isbn);

    let by_title = LookupQuery {
        title: "Dune".to_owned(),
        authors: vec!["Frank Herbert".to_owned()],
        identifiers: BTreeMap::new(),
    };
    let _ = source.fetch(&by_title);
});
