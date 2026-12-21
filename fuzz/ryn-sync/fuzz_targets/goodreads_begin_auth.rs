#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_http::{FakeHttp, Method, Response};
use ryn_sync::{DeveloperKey, GoodreadsService, PendingAuth, SyncService};

const BASE: &str = "https://www.goodreads.com";

// Input: the form-encoded body of the token responses (`oauth_token=...&
// oauth_token_secret=...`). `begin_auth` reads it from `/oauth/request_token` and
// `finish_auth` reads it from `/oauth/access_token`.
fuzz_target!(|data: &[u8]| {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/oauth/request_token"),
        Response::ok(data.to_vec()),
    );
    fake.on(
        Method::Post,
        &format!("{BASE}/oauth/access_token"),
        Response::ok(data.to_vec()),
    );
    let key = DeveloperKey {
        key: "fuzz-key".to_owned(),
        secret: "fuzz-secret".to_owned(),
    };
    let service = GoodreadsService::new(fake, key);
    let _ = service.begin_auth();
    let pending = PendingAuth {
        url: String::new(),
        token: "fuzz-request-token".to_owned(),
        secret: "fuzz-request-secret".to_owned(),
    };
    let _ = service.finish_auth(&pending);
});
