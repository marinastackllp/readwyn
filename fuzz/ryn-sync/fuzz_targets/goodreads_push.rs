#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_api::ReadingStatus;
use ryn_http::{FakeHttp, Method, Response};
use ryn_sync::{BookState, Credentials, DeveloperKey, GoodreadsService, SyncService};

const BASE: &str = "https://www.goodreads.com";

// Input: the body of the `/shelf/add_to_shelf.xml` response. `push` reads the review id
// from it (`review_id_from_shelf_response`) when the remote book has no review id, then
// updates or creates the review.
fuzz_target!(|data: &[u8]| {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Post,
        &format!("{BASE}/shelf/add_to_shelf.xml"),
        Response::ok(data.to_vec()),
    );
    fake.on(Method::Put, &format!("{BASE}/review/"), Response::ok(""));
    fake.on(
        Method::Post,
        &format!("{BASE}/review.xml"),
        Response::ok(""),
    );
    fake.on(
        Method::Post,
        &format!("{BASE}/user_status.xml"),
        Response::ok(""),
    );
    let key = DeveloperKey {
        key: "fuzz-key".to_owned(),
        secret: "fuzz-secret".to_owned(),
    };
    let credentials = Credentials {
        token: "fuzz-token".to_owned(),
        secret: "fuzz-token-secret".to_owned(),
    };
    let local = BookState {
        status: Some(ReadingStatus::CurrentlyReading),
        rating: Some(8),
        review: Some("A review.".to_owned()),
        percent_read: Some(40.0),
        ..BookState::default()
    };
    let service = GoodreadsService::new(fake, key);
    let _ = service.push(&credentials, "50", None, &local);
});
