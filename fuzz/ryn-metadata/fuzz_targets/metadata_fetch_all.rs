#![no_main]

use std::collections::BTreeMap;
use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_http::{FakeHttp, HttpClient, Method, Response};
use ryn_metadata::{GoogleBooksSource, LookupQuery, MetadataSource, OpenLibrarySource};

// Input: the bodies of every response of one metadata fetch with both sources. The byte
// 0xFF (never valid in UTF-8, so never in JSON) separates them: part 0 answers the Open
// Library search, part 1 the edition, part 2 the work, part 3 the Google Books volumes
// request, and part 4 every other request (the covers). A missing part is the first
// part. An input without 0xFF, for example a real response, answers every request.
fuzz_target!(|data: &[u8]| {
    let parts: Vec<&[u8]> = data.split(|&b| b == 0xFF).collect();
    let part = |i: usize| parts.get(i).copied().unwrap_or(parts[0]).to_vec();

    let http = Arc::new(FakeHttp::new());
    // A later route wins, so the catch-all for the covers comes first.
    http.on(Method::Get, "", Response::ok(part(4)));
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
    http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::ok(part(3)),
    );

    let client: Arc<dyn HttpClient> = http.clone();
    let open_library: Arc<dyn MetadataSource> = Arc::new(OpenLibrarySource::new(client.clone()));
    let google: Arc<dyn MetadataSource> = Arc::new(GoogleBooksSource::new(client, None));
    let sources = vec![open_library, google];
    let query = LookupQuery {
        title: "Dune".to_owned(),
        authors: vec!["Frank Herbert".to_owned()],
        identifiers: BTreeMap::new(),
    };
    let _ = ryn_metadata::fetch_all(&sources, http.as_ref(), &query);
});
