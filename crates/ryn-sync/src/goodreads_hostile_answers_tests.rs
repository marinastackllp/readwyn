//! A hostile answer of Goodreads (`docs/security.md`, "Outbound connections"): an id that
//! is not digits builds no request, an answer of two users is refused, and the shelves and
//! the review keep no hidden or control character.

use std::sync::Arc;

use ryn_http::FakeHttp;

use super::*;

fn review(inner: &str) -> RemoteBook {
    let text = format!("<review><book><id>42</id><title>T</title></book>{inner}</review>");
    parse_review(&xml::parse(&text).unwrap()).unwrap()
}

#[test]
fn sec_a_review_id_that_is_not_digits_is_no_id() {
    assert_eq!(review("<id>9001</id>").review_id.as_deref(), Some("9001"));
    assert_eq!(review("<id>../../user/destroy</id>").review_id, None);
}

#[test]
fn sec_shelf_names_get_the_clean_text_rule_and_need_a_letter() {
    let book = review(
        "<shelves><shelf name=\"to&#x200F;-keep\"/><shelf name=\"&#x202E;flehs-ooz&#x202C;\"/>\
         <shelf name=\"   &#x300;   \"/></shelves>",
    );
    assert_eq!(book.state.shelves, ["flehs-ooz", "to-keep"]);
}

#[test]
fn sec_a_review_keeps_no_control_or_tag_character() {
    let book = review("<body>A\u{9b}2J good\u{8d} book.&#xE0001;&#xE0041;\nLine two.\tEnd</body>");
    assert_eq!(
        book.state.review.as_deref(),
        Some("A2J good book.\nLine two.\tEnd")
    );
}

fn service(http: &Arc<FakeHttp>) -> GoodreadsService {
    let key = DeveloperKey {
        key: "test-key".to_owned(),
        secret: "test-secret".to_owned(),
    };
    GoodreadsService::new(http.clone(), key)
}

fn credentials() -> Credentials {
    Credentials {
        token: "test-token".to_owned(),
        secret: "test-token-secret".to_owned(),
    }
}

#[test]
fn sec_an_answer_of_two_users_or_a_user_id_that_climbs_is_refused() {
    for answer in [
        r#"<GoodreadsResponse><user id="666"><name>Someone Else</name></user><user id="42"><name>Zoo Reader</name></user></GoodreadsResponse>"#,
        r#"<GoodreadsResponse><user id="../../shelf/add_to_shelf.xml?name=read&amp;book_id=1&amp;x="/></GoodreadsResponse>"#,
    ] {
        let http = Arc::new(FakeHttp::new());
        http.on(
            Method::Get,
            &format!("{BASE}/api/auth_user"),
            Response::ok(answer),
        );
        let result = service(&http).fetch_library(&credentials());
        assert!(matches!(result, Err(SyncError::Parse(_))), "{result:?}");
        assert_eq!(http.requests().len(), 1, "no review list is asked for");
    }
}

#[test]
fn sec_a_signed_request_follows_no_redirect() {
    let http = Arc::new(FakeHttp::new());
    let _ = service(&http).fetch_library(&credentials());
    let requests = http.requests();
    assert!(!requests.is_empty());
    for request in requests {
        assert_eq!(
            request.redirects,
            ryn_http::Redirects::None,
            "{}",
            request.url
        );
    }
}

#[test]
fn sec_a_review_in_html_is_stored_as_text() {
    let book = review(
        "<body><![CDATA[<p>Good</p><script>alert(1)</script>\
         <img src=\"https://tracker.zoo.invalid/p.gif\" onerror=\"alert(2)\">\
         <a href=\"javascript:alert(3)\">link</a>]]></body>",
    );
    let text = book.state.review.unwrap();
    assert_eq!(text, "Good\nlink");
}
