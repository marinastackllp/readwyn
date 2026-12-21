#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_http::{FakeHttp, Method, Response};
use ryn_sync::{Credentials, DeveloperKey, GoodreadsService, SyncService};

const BASE: &str = "https://www.goodreads.com";

// Input: the body of the `/book/id_to_work_id/` response to three book ids. The service
// sends the request with the statuses 200 and 207 of a real answer, then with status 500, so
// the error path that keeps part of the body (`check_status`, `redact`) also runs.
fuzz_target!(|data: &[u8]| {
    let key = DeveloperKey {
        key: "fuzz-key".to_owned(),
        secret: "fuzz-secret".to_owned(),
    };
    let credentials = Credentials {
        token: "fuzz-token".to_owned(),
        secret: "fuzz-token-secret".to_owned(),
    };
    let books = ["50".to_owned(), "51".to_owned(), "52".to_owned()];
    for status in [200u16, 207, 500] {
        let fake = Arc::new(FakeHttp::new());
        fake.on(
            Method::Get,
            &format!("{BASE}/book/id_to_work_id/"),
            Response::new(status, data.to_vec()),
        );
        let service = GoodreadsService::new(fake, key.clone());
        let _ = service.work_ids(&credentials, &books);
    }
});
