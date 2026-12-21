#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_server::opds::http::read_request;

// The bytes come from any device on the network, before the authentication.
fuzz_target!(|data: &[u8]| {
    let mut input: &[u8] = data;
    for _ in 0..16 {
        let Ok(request) = read_request(&mut input) else {
            break;
        };
        let _ = request.header("Host");
        let _ = request.header("Connection");
        let _ = request.param("q");
        let _ = request.param("page");
        let _ = request.basic_auth();
    }
});
