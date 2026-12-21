//! The service controls the text of each review. `GoodreadsService::fetch_library` refuses a
//! review longer than `MAX_REVIEW`, and stops when the text that it keeps passes
//! `MAX_LIBRARY_BYTES` (`docs/security.md`). Both give an error and no partial list.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ryn_http::{HttpClient, HttpError, Request, Response};
use ryn_sync::{
    Credentials, DeveloperKey, GoodreadsService, MAX_LIBRARY_BYTES, MAX_REVIEW, OAuthClock,
    RemoteBook, SyncError, SyncService,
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

/// A service that answers the review list with `pages` pages of `count` reviews, each with
/// a body of `review` bytes.
struct Service {
    count: usize,
    review: String,
    pages: usize,
    sent: AtomicUsize,
}

impl Service {
    fn new(count: usize, review: usize, pages: usize) -> Arc<Service> {
        Arc::new(Service {
            count,
            review: "r".repeat(review),
            pages,
            sent: AtomicUsize::new(0),
        })
    }

    /// Page `n` (from 1) of the list.
    fn page(&self, n: usize) -> Vec<u8> {
        let (end, total) = (n * self.count, self.pages * self.count);
        let mut page = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
             <GoodreadsResponse><reviews start=\"1\" end=\"{end}\" total=\"{total}\">"
        );
        for i in 0..self.count {
            let id = (n - 1) * self.count + i + 1;
            page.push_str(&format!(
                "<review><id>{id}</id><book><id>{id}</id><title>T</title></book><body>{}</body></review>",
                self.review
            ));
        }
        page.push_str("</reviews></GoodreadsResponse>");
        page.into_bytes()
    }
}

impl HttpClient for Service {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        if request.url.contains("/api/auth_user") {
            return Ok(Response::ok(
                "<GoodreadsResponse><user id=\"4242\"><name>R</name></user></GoodreadsResponse>",
            ));
        }
        if request.url.contains("/review/list/") {
            let n = self.sent.fetch_add(1, Ordering::SeqCst) + 1;
            return Ok(Response::ok(self.page(n.min(self.pages))));
        }
        Ok(Response::new(404, "not found"))
    }
}

fn fetch(service: Arc<Service>) -> Result<Vec<RemoteBook>, SyncError> {
    let goodreads = GoodreadsService::with_clock(
        service,
        DeveloperKey {
            key: "test-key".to_owned(),
            secret: "test-secret".to_owned(),
        },
        Arc::new(FixedClock),
    );
    let credentials = Credentials {
        token: "test-token".to_owned(),
        secret: "test-token-secret".to_owned(),
    };
    // The largest fetch reads 128 MiB of reviews: 1.5 s of CPU time in a quiet run, with
    // ryn-sync and ryn-parse at opt-level 2 (`Cargo.toml`). The budget is about ten times
    // that.
    ryn_test_rules::cpu::within(
        Duration::from_secs(15),
        "fetch_library of the review list",
        move || goodreads.fetch_library(&credentials),
    )
}

#[test]
fn sec_fetch_library_refuses_a_review_over_the_review_limit() {
    let books = fetch(Service::new(1, MAX_REVIEW, 1)).expect("a review of the limit");
    assert_eq!(
        books[0].state.review.as_ref().map(String::len),
        Some(MAX_REVIEW)
    );
    let longer = fetch(Service::new(1, MAX_REVIEW + 1, 1));
    assert!(
        matches!(longer, Err(SyncError::Parse(_))),
        "a review of {} bytes comes in: {:?}",
        MAX_REVIEW + 1,
        longer.map(|books| books.len())
    );
}

#[test]
fn sec_fetch_library_caps_the_bytes_that_it_keeps() {
    // Pages of 200 reviews of 512 KiB: 100 MiB of text each. The list ends after twice the
    // limit, so a fetch without the limit ends too.
    let review = 512 * 1024;
    let per_page = 200 * review;
    let limit = MAX_LIBRARY_BYTES.min(128 << 20);
    let service = Service::new(200, review, (2 * limit).div_ceil(per_page));
    let result = fetch(service.clone());
    let sent = service.sent.load(Ordering::SeqCst);
    assert!(
        matches!(result, Err(SyncError::Parse(_))),
        "fetch_library kept {:?} books over {sent} pages",
        result.map(|books| books.len())
    );
    // The fetch stops at the page that passes the limit.
    assert!(sent <= limit / per_page + 1, "{sent} pages");
}
