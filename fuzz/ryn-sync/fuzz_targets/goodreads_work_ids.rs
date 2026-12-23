#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_http::{FakeHttp, Method, Response};
use ryn_sync::{Credentials, DeveloperKey, GoodreadsService, SyncService};

const BASE: &str = "https://www.goodreads.com";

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
