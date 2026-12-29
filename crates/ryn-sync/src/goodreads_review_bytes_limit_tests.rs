use ryn_http::FakeHttp;

use super::*;

/// Page 1 gives the user the reviews 1 to `count`, page 2 the next `count`, and so on.
fn library(pages: usize, count: usize, review: usize) -> Arc<FakeHttp> {
    let http = Arc::new(FakeHttp::new());
    http.on(
        Method::Get,
        &format!("{BASE}/api/auth_user"),
        Response::ok(r#"<GoodreadsResponse><user id="4242"/></GoodreadsResponse>"#),
    );
    let review = "r".repeat(review);
    let total = pages * count;
    for page in 1..=pages {
        let end = page * count;
        let reviews: String = (end - count + 1..=end)
            .map(|id| {
                format!(
                    "<review><id>{id}</id><book><id>{id}</id><title>T</title></book>\
                     <body>{review}</body></review>"
                )
            })
            .collect();
        http.on(
            Method::Get,
            &format!("{BASE}/review/list/4242.xml?v=2&shelf=all&per_page=200&page={page}"),
            Response::ok(format!(
                "<GoodreadsResponse><reviews end=\"{end}\" total=\"{total}\">{reviews}</reviews>\
                 </GoodreadsResponse>"
            )),
        );
    }
    http
}

fn fetch(http: &Arc<FakeHttp>) -> Result<Vec<RemoteBook>, SyncError> {
    let key = DeveloperKey {
        key: "test-key".to_owned(),
        secret: "test-secret".to_owned(),
    };
    let credentials = Credentials {
        token: "test-token".to_owned(),
        secret: "test-token-secret".to_owned(),
    };
    GoodreadsService::new(http.clone(), key).fetch_library(&credentials)
}

fn pages_sent(http: &FakeHttp) -> usize {
    http.requests_to(Method::Get, "/review/list/").len()
}

#[test]
fn sec_fetch_library_refuses_a_review_over_the_review_limit() {
    let books = fetch(&library(1, 1, MAX_REVIEW)).unwrap();
    assert_eq!(
        books[0].state.review.as_ref().map(String::len),
        Some(MAX_REVIEW)
    );
    let longer = fetch(&library(1, 1, MAX_REVIEW + 1));
    assert!(matches!(longer, Err(SyncError::Parse(_))));
}

#[test]
fn sec_fetch_library_caps_the_bytes_that_it_keeps() {
    let quarter = MAX_LIBRARY_BYTES / 4;
    let under = library(4, 1, quarter - 100);
    assert_eq!(fetch(&under).unwrap().len(), 4);

    let over = library(8, 1, quarter);
    assert!(matches!(fetch(&over), Err(SyncError::Parse(_))));
    assert_eq!(pages_sent(&over), 4, "the read stops at the limit");
}
