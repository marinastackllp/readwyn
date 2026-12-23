use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use ryn_http::{HttpClient, HttpError, Request, Response};
use ryn_sync::{Credentials, DeveloperKey, GoodreadsService, OAuthClock, SyncService};

const REQUESTED_PAGE_SIZE: usize = 200;
const PAGE_LIMIT: usize = 500;
const HONEST_MAXIMUM: usize = REQUESTED_PAGE_SIZE * PAGE_LIMIT;
const REVIEWS_PER_PAGE: usize = 400;

struct FixedClock;

impl OAuthClock for FixedClock {
    fn timestamp(&self) -> u64 {
        1_700_000_000
    }

    fn nonce(&self) -> String {
        "fixednonce".to_owned()
    }
}

struct HostileService {
    page: Vec<u8>,
    pages_sent: AtomicUsize,
}

impl HostileService {
    fn new() -> HostileService {
        let mut body = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
             <GoodreadsResponse><reviews start=\"1\" end=\"1\" total=\"2\">",
        );
        for i in 0..REVIEWS_PER_PAGE {
            body.push_str(&format!("<review><book><id>{}</id></book></review>", i + 1));
        }
        body.push_str("</reviews></GoodreadsResponse>");
        HostileService {
            page: body.into_bytes(),
            pages_sent: AtomicUsize::new(0),
        }
    }
}

impl HttpClient for HostileService {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        if request.url.contains("/api/auth_user") {
            return Ok(Response::ok(
                "<GoodreadsResponse><user id=\"4242\"><name>R</name></user></GoodreadsResponse>",
            ));
        }
        if request.url.contains("/review/list/") {
            self.pages_sent.fetch_add(1, Ordering::SeqCst);
            return Ok(Response::ok(self.page.clone()));
        }
        Ok(Response::new(404, "not found"))
    }
}

#[test]
fn sec_fetch_library_caps_the_total_number_of_reviews() {
    let http = Arc::new(HostileService::new());
    let service = GoodreadsService::with_clock(
        http.clone(),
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

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = service.fetch_library(&credentials).map(|books| books.len());
        let _ = tx.send(result);
    });
    let result = rx
        .recv_timeout(Duration::from_secs(60))
        .expect("fetch_library did not end within 60 s against a hostile service");

    let pages = http.pages_sent.load(Ordering::SeqCst);
    match result {
        Err(_) => {}
        Ok(count) => assert!(
            count <= HONEST_MAXIMUM,
            "fetch_library collected {count} books over {pages} pages, more than \
             {HONEST_MAXIMUM} ({REQUESTED_PAGE_SIZE} per page x {PAGE_LIMIT} pages): \
             the service controls the review count of a page and the end and total \
             attributes, so the total has no bound"
        ),
    }
}
