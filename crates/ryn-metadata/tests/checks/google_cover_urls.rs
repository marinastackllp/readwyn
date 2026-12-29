use std::sync::Arc;

use ryn_http::{FakeHttp, Method, Response};
use ryn_metadata::{GoogleBooksSource, LookupQuery, MetadataSource, fetch_all};

const VOLUMES_API: &str = "https://www.googleapis.com/books/v1/volumes";

#[test]
fn sec_google_cover_url_only_https_to_google_hosts() {
    for thumbnail in [
        "HTTP://192.168.1.1/apply.cgi?action=reboot",
        "https://127.0.0.1:8080/admin?x=1",
    ] {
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
        http.on(
            Method::Get,
            &format!("{VOLUMES_API}?q="),
            Response::ok(body),
        );
        let sources: Vec<Arc<dyn MetadataSource>> =
            vec![Arc::new(GoogleBooksSource::new(http.clone(), None))];
        let query = LookupQuery {
            title: "Dune".into(),
            authors: vec!["Frank Herbert".into()],
            identifiers: [("isbn".to_owned(), "9780441172719".to_owned())].into(),
        };

        let (merged, _) = fetch_all(&sources, http.as_ref(), &query).unwrap();

        assert_eq!(merged.sources_used, ["google"], "the volume is read");
        let urls: Vec<String> = http.requests().into_iter().map(|r| r.url).collect();
        assert!(
            urls.iter().all(|url| url.starts_with(VOLUMES_API)),
            "the thumbnail {thumbnail:?} made the app send the requests {urls:?}"
        );
    }
}
