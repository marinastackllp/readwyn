#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_http::{FakeHttp, Method, Response};
use ryn_sync::{Credentials, DeveloperKey, GoodreadsService, SyncService};

const BASE: &str = "https://www.goodreads.com";
const AUTH_USER: &str =
    r#"<GoodreadsResponse><user id="4242"><name>R</name></user></GoodreadsResponse>"#;
const EMPTY_LIST: &str =
    r#"<GoodreadsResponse><reviews start="0" end="0" total="0"></reviews></GoodreadsResponse>"#;

// Input: one response body of `fetch_library`. If the input contains `<reviews`, it is
// the first page of the review list (`parse_review`, the paging attributes); otherwise it
// is the `/api/auth_user` response (the user id). A page after the first gets status 404,
// so one run sends at most three requests.
fuzz_target!(|data: &[u8]| {
    let is_list = data.windows(8).any(|w| w == b"<reviews");
    let fake = Arc::new(FakeHttp::new());
    if is_list {
        fake.on(
            Method::Get,
            &format!("{BASE}/api/auth_user"),
            Response::ok(AUTH_USER),
        );
        fake.on(
            Method::Get,
            &format!("{BASE}/review/list/4242.xml?v=2&shelf=all&per_page=200&page=1"),
            Response::ok(data.to_vec()),
        );
    } else {
        fake.on(
            Method::Get,
            &format!("{BASE}/api/auth_user"),
            Response::ok(data.to_vec()),
        );
        fake.on(
            Method::Get,
            &format!("{BASE}/review/list/"),
            Response::ok(EMPTY_LIST),
        );
    }
    let key = DeveloperKey {
        key: "fuzz-key".to_owned(),
        secret: "fuzz-secret".to_owned(),
    };
    let credentials = Credentials {
        token: "fuzz-token".to_owned(),
        secret: "fuzz-token-secret".to_owned(),
    };
    let service = GoodreadsService::new(fake, key);
    let _ = service.fetch_library(&credentials);
});
