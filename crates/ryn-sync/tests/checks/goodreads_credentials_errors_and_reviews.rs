use std::sync::Arc;

use ryn_api::ReadingStatus;
use ryn_http::{FakeHttp, Method, Response};
use ryn_sync::{
    BookState, Credentials, DeveloperKey, GoodreadsService, OAuthClock, SyncError, SyncService,
};

const BASE: &str = "https://www.goodreads.com";

struct FixedClock;

impl OAuthClock for FixedClock {
    fn timestamp(&self) -> u64 {
        1_700_000_000
    }

    fn nonce(&self) -> String {
        "fixednonce".to_owned()
    }
}

fn service(fake: &Arc<FakeHttp>) -> GoodreadsService {
    GoodreadsService::with_clock(
        fake.clone(),
        DeveloperKey {
            key: "test-key".to_owned(),
            secret: "test-secret".to_owned(),
        },
        Arc::new(FixedClock),
    )
}

fn credentials() -> Credentials {
    Credentials {
        token: "test-token".to_owned(),
        secret: "test-token-secret".to_owned(),
    }
}

#[test]
fn mut_missing_or_half_empty_credentials_are_not_connected() {
    let local = BookState {
        status: Some(ReadingStatus::ToRead),
        ..BookState::default()
    };
    for half in [
        Credentials {
            token: "test-token".to_owned(),
            secret: String::new(),
        },
        Credentials {
            token: String::new(),
            secret: "test-token-secret".to_owned(),
        },
        Credentials {
            token: String::new(),
            secret: String::new(),
        },
    ] {
        let fake = Arc::new(FakeHttp::new());
        let service = service(&fake);
        assert!(
            matches!(service.fetch_library(&half), Err(SyncError::NotConnected)),
            "fetch_library with {half:?}"
        );
        assert!(
            matches!(
                service.push(&half, "50", None, &local),
                Err(SyncError::NotConnected)
            ),
            "push with {half:?}"
        );
        assert!(fake.requests().is_empty(), "a request went out");
    }
}

#[test]
fn mut_redacted_error_keeps_the_rest_of_the_body() {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/api/auth_user"),
        Response::new(
            401,
            "bad token test-token with secret test-token-secret for key test-key/test-secret",
        ),
    );
    let error = service(&fake).fetch_library(&credentials()).unwrap_err();
    let debug = format!("{error:?}");
    for secret in ["test-token", "test-key", "test-secret"] {
        assert!(!debug.contains(secret), "{debug}");
    }
    match error {
        SyncError::Status(status, message) => {
            assert_eq!(status, 401);
            assert_eq!(
                message,
                "bad token [redacted] with secret [redacted] for key [redacted]/[redacted]"
            );
        }
        other => panic!("expected a status error, got {other:?}"),
    }
}

#[test]
fn mut_push_creates_no_empty_review() {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Post,
        &format!("{BASE}/shelf/add_to_shelf.xml"),
        Response::ok("<shelf></shelf>"),
    );
    fake.on(
        Method::Post,
        &format!("{BASE}/review.xml"),
        Response::new(201, "<review><id>3001</id></review>"),
    );
    let local = BookState {
        status: Some(ReadingStatus::ToRead),
        ..BookState::default()
    };
    service(&fake)
        .push(&credentials(), "50", None, &local)
        .unwrap();
    let paths: Vec<(Method, String)> = fake
        .requests()
        .into_iter()
        .map(|r| {
            let path = r.url.strip_prefix(BASE).unwrap_or(&r.url).to_owned();
            (r.method, path)
        })
        .collect();
    assert_eq!(
        paths,
        [(Method::Post, "/shelf/add_to_shelf.xml".to_owned())],
        "the push sends a review without data"
    );
}
