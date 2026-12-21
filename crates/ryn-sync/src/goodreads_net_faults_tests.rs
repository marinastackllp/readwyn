//! The faults of the network of a request to Goodreads (`docs/storage.md`, "Faults of the
//! network"): each failed request keeps its [`NetFault`], and a web page in place of the
//! answer is the page of a portal, also before the parse of a token answer or of XML.

use super::*;
use ryn_http::{FakeHttp, HttpError, NetFault};

const PORTAL: &str = "<!DOCTYPE html><html><head><title>Sign in to the network</title></head>\
<body><form><input name=\"room\"></form></body></html>";

const AUTH_USER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<GoodreadsResponse><user id=\"4242\"><name>Test Reader</name></user></GoodreadsResponse>";

fn service(fake: &Arc<FakeHttp>) -> GoodreadsService {
    GoodreadsService::new(
        fake.clone(),
        DeveloperKey {
            key: "test-key".to_owned(),
            secret: "test-secret".to_owned(),
        },
    )
}

fn credentials() -> Credentials {
    Credentials {
        token: "test-token".to_owned(),
        secret: "test-token-secret".to_owned(),
    }
}

fn pending() -> PendingAuth {
    PendingAuth {
        url: format!("{BASE}/oauth/authorize?oauth_token=request-token"),
        token: "request-token".to_owned(),
        secret: "request-secret".to_owned(),
    }
}

#[test]
fn a_failed_request_keeps_its_fault_of_the_network() {
    for fault in [
        NetFault::Lost,
        NetFault::Slow,
        NetFault::NoName,
        NetFault::Portal,
    ] {
        let fake = Arc::new(FakeHttp::new());
        fake.fail(
            Method::Get,
            &format!("{BASE}/oauth/request_token"),
            HttpError::net(fault, "Peer disconnected"),
        );
        let error = service(&fake).begin_auth().unwrap_err();
        assert_eq!(error.net_fault(), Some(fault), "{error:?}");
    }
}

#[test]
fn an_error_of_the_request_itself_is_no_fault_of_the_network() {
    let fake = Arc::new(FakeHttp::new());
    fake.fail(
        Method::Get,
        &format!("{BASE}/oauth/request_token"),
        HttpError::Transport("too many redirects".to_owned()),
    );
    let error = service(&fake).begin_auth().unwrap_err();
    assert_eq!(error.net_fault(), None, "{error:?}");
    assert!(matches!(error, SyncError::Network(_)), "{error:?}");
}

#[test]
fn the_fault_of_a_failed_request_hides_the_secrets() {
    let fake = Arc::new(FakeHttp::new());
    fake.fail(
        Method::Get,
        &format!("{BASE}/api/auth_user"),
        HttpError::net(NetFault::Lost, "reset at test-token test-secret"),
    );
    let error = service(&fake).fetch_library(&credentials()).unwrap_err();
    assert_eq!(error.net_fault(), Some(NetFault::Lost));
    let text = error.to_string();
    assert!(!text.contains("test-token"), "{text}");
    assert!(!text.contains("test-secret"), "{text}");
}

#[test]
fn a_portal_page_in_place_of_the_request_token_is_the_fault_portal() {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/oauth/request_token"),
        Response::ok(PORTAL),
    );
    let error = service(&fake).begin_auth().unwrap_err();
    assert_eq!(error.net_fault(), Some(NetFault::Portal), "{error:?}");
}

#[test]
fn a_portal_page_in_place_of_the_access_token_is_the_fault_portal() {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Post,
        &format!("{BASE}/oauth/access_token"),
        Response::ok(PORTAL),
    );
    let error = service(&fake).finish_auth(&pending()).unwrap_err();
    assert_eq!(error.net_fault(), Some(NetFault::Portal), "{error:?}");
}

#[test]
fn a_portal_page_in_place_of_the_xml_is_the_fault_portal() {
    // The portal answers the first request.
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/api/auth_user"),
        Response::ok(PORTAL),
    );
    let error = service(&fake).fetch_library(&credentials()).unwrap_err();
    assert_eq!(error.net_fault(), Some(NetFault::Portal), "{error:?}");

    // The portal answers the second request: the list of the shelves.
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/api/auth_user"),
        Response::ok(AUTH_USER),
    );
    fake.on(
        Method::Get,
        &format!("{BASE}/review/list/"),
        Response::ok(PORTAL),
    );
    let error = service(&fake).fetch_library(&credentials()).unwrap_err();
    assert_eq!(error.net_fault(), Some(NetFault::Portal), "{error:?}");
}

#[test]
fn the_status_511_is_the_fault_portal() {
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/oauth/request_token"),
        Response::new(511, "sign in"),
    );
    let error = service(&fake).begin_auth().unwrap_err();
    assert_eq!(error.net_fault(), Some(NetFault::Portal), "{error:?}");
}

#[test]
fn a_web_page_with_an_error_status_stays_an_error_of_the_service() {
    // Goodreads can answer an error with its own web page: the status tells it.
    let fake = Arc::new(FakeHttp::new());
    fake.on(
        Method::Get,
        &format!("{BASE}/oauth/request_token"),
        Response::new(500, PORTAL),
    );
    let error = service(&fake).begin_auth().unwrap_err();
    assert!(matches!(error, SyncError::Status(500, _)), "{error:?}");
    assert_eq!(error.net_fault(), None);
}
