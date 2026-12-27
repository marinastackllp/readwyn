use ryn_http::FakePaceClock;

use super::*;
use crate::support::{ACCOUNT, FakeServer, TOKEN};

fn access() -> Access {
    Access::new(ACCOUNT, TOKEN).unwrap()
}

#[test]
fn the_list_has_the_objects_of_each_page() {
    let server = FakeServer {
        page: 2,
        ..FakeServer::default()
    };
    for n in 0..5 {
        server.store(&format!("books/{n}"), b"x");
    }
    server.store("fonts/1", b"x");
    let clock = FakePaceClock::default();
    let bucket = Bucket::new(&server, &clock, access());
    let keys: Vec<String> = bucket.list("books/").unwrap().into_keys().collect();
    assert_eq!(
        keys,
        ["books/0", "books/1", "books/2", "books/3", "books/4"]
    );
}

#[test]
fn an_object_that_is_not_there_is_none() {
    let server = FakeServer::default();
    server.store("book-lists/a.json.old", b"x");
    let clock = FakePaceClock::default();
    let bucket = Bucket::new(&server, &clock, access());
    assert_eq!(bucket.get("book-lists/a.json", 10).unwrap(), None);
    server.store("book-lists/a.json", b"list");
    assert_eq!(
        bucket.get("book-lists/a.json", 10).unwrap().as_deref(),
        Some(b"list".as_slice())
    );
}

#[test]
fn a_busy_api_gets_the_request_again_and_a_refusal_does_not() {
    let server = FakeServer::default();
    let clock = FakePaceClock::default();
    let bucket = Bucket::new(&server, &clock, access());
    *server.next_api.lock() = vec![Response::new(503, ""), Response::new(429, "")];
    bucket.put("books/a", vec![1], "a/b", "public").unwrap();
    assert_eq!(clock.waits(), [PAUSE, PAUSE]);

    *server.next_api.lock() = vec![Response::new(503, ""); TRIES as usize];
    assert!(bucket.list("books/").unwrap_err().contains("HTTP 503"));

    let before = server.requests.lock().len();
    *server.next_api.lock() = vec![Response::new(403, "")];
    assert!(bucket.list("books/").unwrap_err().contains("HTTP 403"));
    assert_eq!(server.requests.lock().len(), before + 1);
}

#[test]
fn sec_no_message_holds_the_token_or_the_account() {
    let server = FakeServer::default();
    let clock = FakePaceClock::default();
    let bucket = Bucket::new(&server, &clock, access());
    let body =
        format!(r#"{{"success":false,"errors":[{{"message":"bad token {TOKEN} of {ACCOUNT}"}}]}}"#);
    for status in [200, 400] {
        *server.next_api.lock() = vec![Response::new(status, body.clone())];
        let error = bucket.list("books/").unwrap_err();
        assert!(error.contains("bad token [token] of [account]"), "{error}");
        assert!(!error.contains(TOKEN) && !error.contains(ACCOUNT));
    }
}

#[test]
fn sec_a_message_that_is_cut_holds_no_part_of_the_token() {
    let server = FakeServer::default();
    let clock = FakePaceClock::default();
    let bucket = Bucket::new(&server, &clock, access());
    for before in 280..300 {
        let words = "x".repeat(before);
        let body = format!(r#"{{"success":false,"errors":[{{"message":"{words}{TOKEN}"}}]}}"#);
        *server.next_api.lock() = vec![Response::new(400, body)];
        let error = bucket.list("books/").unwrap_err();
        assert!(!error.contains(&TOKEN[..3]), "{error}");
    }
}

#[test]
fn an_answer_in_another_form_is_an_error() {
    let server = FakeServer::default();
    let clock = FakePaceClock::default();
    let bucket = Bucket::new(&server, &clock, access());
    for body in [
        "<html>",
        "{}",
        r#"{"success":true}"#,
        r#"{"success":true,"result":[{"key":"a"}]}"#,
        r#"{"success":true,"result":[],"result_info":{"is_truncated":true}}"#,
    ] {
        *server.next_api.lock() = vec![Response::ok(body)];
        assert!(bucket.list("books/").is_err(), "{body}");
    }
}
