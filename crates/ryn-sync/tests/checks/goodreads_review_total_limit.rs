use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_http::{HttpClient, HttpError, Request, Response};
use ryn_sync::{
    Credentials, DeveloperKey, GoodreadsService, OAuthClock, RemoteBook, SyncError, SyncService,
};

struct FixedClock;

impl OAuthClock for FixedClock {
    fn timestamp(&self) -> u64 {
        1_700_000_000
    }

    fn nonce(&self) -> String {
        "fixednonce".to_owned()
    }
}

struct ReviewList<F> {
    page: F,
    sent: AtomicUsize,
}

impl<F: Fn(usize) -> String + Send + Sync> HttpClient for ReviewList<F> {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        if request.url.contains("/api/auth_user") {
            return Ok(Response::ok(
                r#"<GoodreadsResponse><user id="4242"/></GoodreadsResponse>"#,
            ));
        }
        assert!(request.url.contains("/review/list/"), "{}", request.url);
        let page = self.sent.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(Response::ok((self.page)(page)))
    }
}

/// `page` gives the body of page `n`, from 1. The result has the number of pages that the read asked
/// for.
fn fetch(
    page: impl Fn(usize) -> String + Send + Sync + 'static,
) -> (Result<Vec<RemoteBook>, SyncError>, usize) {
    let http = Arc::new(ReviewList {
        page,
        sent: AtomicUsize::new(0),
    });
    let key = DeveloperKey {
        key: "test-key".to_owned(),
        secret: "test-secret".to_owned(),
    };
    let credentials = Credentials {
        token: "test-token".to_owned(),
        secret: "test-token-secret".to_owned(),
    };
    let service = GoodreadsService::with_clock(http.clone(), key, Arc::new(FixedClock));
    let books = service.fetch_library(&credentials);
    (books, http.sent.load(Ordering::SeqCst))
}

fn page(reviews: usize, end: usize, total: usize) -> String {
    let reviews: String = (1..=reviews)
        .map(|id| format!("<review><book><id>{id}</id></book></review>"))
        .collect();
    format!(
        "<GoodreadsResponse><reviews end=\"{end}\" total=\"{total}\">{reviews}</reviews>\
         </GoodreadsResponse>"
    )
}

#[test]
fn a_page_of_the_review_list_has_at_most_200_reviews() {
    let (books, _) = fetch(|_| page(200, 200, 200));
    assert_eq!(books.unwrap().len(), 200);
    let (books, sent) = fetch(|n| page(201, n * 201, 1_000_000));
    assert!(matches!(books, Err(SyncError::Parse(_))), "{books:?}");
    assert_eq!(sent, 1);
}

#[test]
fn a_review_list_that_does_not_go_on_is_an_error() {
    let (books, sent) = fetch(|_| page(1, 1, 3));
    assert!(matches!(books, Err(SyncError::Parse(_))), "{books:?}");
    assert_eq!(sent, 2);
}

#[test]
fn sec_a_review_list_without_an_end_stops_after_500_pages() {
    let (books, sent) = fetch(|n| page(1, n, n + 1));
    assert!(matches!(books, Err(SyncError::Parse(_))), "{books:?}");
    assert_eq!(sent, 500);
}
