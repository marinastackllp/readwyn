use ryn_client::files;
use ryn_protocol::wire::Call;

use crate::fake::{Answer, Fake, before_the_client_gives_up};

#[test]
fn sec_an_answer_that_has_no_body_in_the_protocol_reads_none() {
    let server = Fake::hostile(|_| Answer::HeaderOfBody(1 << 30));
    let pool = server.pool();
    let is_refused =
        before_the_client_gives_up(move || pool.call::<serde_json::Value>(Call::Ping).is_err());
    assert_eq!(is_refused, Some(true), "a typed call");
    let pool = server.pool();
    let is_refused = before_the_client_gives_up(move || {
        files::upload_bytes(&pool, "x", None, b"some bytes").is_err()
    });
    assert_eq!(is_refused, Some(true), "an upload");
    assert_eq!(server.count(|call| matches!(call, Call::Ping)), 1);
    let is_upload = |call: &Call| matches!(call, Call::PutFile { .. });
    assert_eq!(server.count(is_upload), 1);
}
