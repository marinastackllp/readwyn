#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_http::{FakeHttp, Method, Response};

fuzz_target!(|data: &[u8]| {
    let http = FakeHttp::new();
    http.on(Method::Get, "https://", Response::ok(data.to_vec()));
    let _ = ryn_metadata::download_cover(
        &http,
        "https://covers.openlibrary.org/b/id/15166231-L.jpg?default=false",
    );
});
