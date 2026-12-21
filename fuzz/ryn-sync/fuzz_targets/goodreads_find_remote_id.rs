#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_http::{FakeHttp, Method, Response};
use ryn_sync::{Credentials, DeveloperKey, GoodreadsService, SyncService};

const BASE: &str = "https://www.goodreads.com";

// Input: the body of the `/book/isbn_to_id/` response. The service sends the request with
// status 200 first, then again with status 500, so the error path that keeps part of the
// body (`check_status`, `redact`) also runs.
fuzz_target!(|data: &[u8]| {
    let key = DeveloperKey {
        key: "fuzz-key".to_owned(),
        secret: "fuzz-secret".to_owned(),
    };
    let credentials = Credentials {
        token: "fuzz-token".to_owned(),
        secret: "fuzz-token-secret".to_owned(),
    };
    for status in [200u16, 500] {
        let fake = Arc::new(FakeHttp::new());
        fake.on(
            Method::Get,
            &format!("{BASE}/book/isbn_to_id/"),
            Response::new(status, data.to_vec()),
        );
        let service = GoodreadsService::new(fake, key.clone());
        let _ = service.find_remote_id(&credentials, "9788100000001");
    }
});
