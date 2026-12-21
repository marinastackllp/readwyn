//! The Google Books cover URL comes from the volumes response. A hostile response must not
//! make the app send a GET request to the LAN or to loopback, or fetch the cover over plain
//! HTTP: every request that `fetch_all` sends for a Google Books result goes over https to
//! a Google host.

use std::sync::Arc;

use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{GoogleBooksSource, LookupQuery, MetadataSource, fetch_all};

const VOLUMES_URL: &str = "https://www.googleapis.com/books/v1/volumes?q=";

fn is_google_https(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if authority.contains('@') {
        return false;
    }
    let host = authority.split(':').next().unwrap_or_default();
    host == "www.googleapis.com"
        || host == "books.google.com"
        || host == "books.googleusercontent.com"
        || host.ends_with(".googleusercontent.com")
}

/// Runs `fetch_all` with only Google Books, where the volumes response gives `thumbnail`
/// as the cover link. Returns the URLs of every request.
fn requests_for_thumbnail(thumbnail: &str) -> Vec<String> {
    let body = serde_json::json!({
        "items": [{
            "id": "B1hSG45JCX4C",
            "volumeInfo": {
                "description": "A book.",
                "imageLinks": { "thumbnail": thumbnail }
            }
        }]
    })
    .to_string();
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, VOLUMES_URL, Response::ok(body));
    // An image body for any other URL, so that a request that goes out also succeeds.
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
    jpeg.resize(4096, 0);
    http.on(Method::Get, "HTTP://", Response::ok(jpeg.clone()));
    http.on(Method::Get, "http://", Response::ok(jpeg.clone()));
    http.on(Method::Get, "https://127.0.0.1", Response::ok(jpeg));

    let sources: Vec<Arc<dyn MetadataSource>> =
        vec![Arc::new(GoogleBooksSource::new(http.clone(), None))];
    let query = LookupQuery {
        title: "Dune".into(),
        authors: vec!["Frank Herbert".into()],
        identifiers: [("isbn".to_owned(), "9780441172719".to_owned())].into(),
    };
    let _ = fetch_all(&sources, http.as_ref(), &query);
    http.requests().into_iter().map(|r| r.url).collect()
}

#[test]
fn sec_google_cover_url_only_https_to_google_hosts() {
    for thumbnail in [
        "HTTP://192.168.1.1/apply.cgi?action=reboot",
        "https://127.0.0.1:8080/admin?x=1",
    ] {
        let urls = requests_for_thumbnail(thumbnail);
        assert!(
            urls.first().is_some_and(|u| u.starts_with(VOLUMES_URL)),
            "the first request goes to the volumes API: {urls:?}"
        );
        for url in &urls {
            assert!(
                is_google_https(url),
                "the thumbnail {thumbnail:?} made the app send a request to {url:?}, \
                 which is not https on a Google host"
            );
        }
    }
}
