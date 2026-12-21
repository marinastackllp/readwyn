#![no_main]

use std::collections::BTreeMap;
use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{GoogleBooksSource, LookupQuery, MetadataSource};

// Input: the body of a response of the Google Books volumes API. The target looks a book
// up once by its ISBN and once by its title and author; every volumes request gets the
// body with status 200.
fuzz_target!(|data: &[u8]| {
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::ok(data.to_vec()),
    );
    let source = GoogleBooksSource::new(http, Some("key".to_owned()));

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
