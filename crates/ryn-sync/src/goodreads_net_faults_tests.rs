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
fn a_page_of_a_portal_in_place_of_an_answer_is_the_fault_portal() {
    let request_token = format!("{BASE}/oauth/request_token");
    let access_token = format!("{BASE}/oauth/access_token");
    let auth_user = format!("{BASE}/api/auth_user");
    let review_list = format!("{BASE}/review/list/");
    let portal = || Response::ok(PORTAL);
    type Call = fn(&GoodreadsService) -> SyncError;
    let begin: Call = |service| service.begin_auth().unwrap_err();
    let finish: Call = |service| service.finish_auth(&pending()).unwrap_err();
    let fetch: Call = |service| service.fetch_library(&credentials()).unwrap_err();
    for (what, answers, call) in [
        (
            "the request token",
            vec![(Method::Get, &request_token, portal())],
            begin,
        ),
        (
            "the access token",
            vec![(Method::Post, &access_token, portal())],
            finish,
        ),
        ("the user", vec![(Method::Get, &auth_user, portal())], fetch),
        (
            "the review list",
            vec![
                (Method::Get, &auth_user, Response::ok(AUTH_USER)),
                (Method::Get, &review_list, portal()),
            ],
            fetch,
        ),
        (
            "the status 511",
            vec![(Method::Get, &request_token, Response::new(511, "sign in"))],
            begin,
        ),
    ] {
        let fake = Arc::new(FakeHttp::new());
        for (method, url, response) in answers {
            fake.on(method, url, response);
        }
        let error = call(&service(&fake));
        assert_eq!(
            error.net_fault(),
            Some(NetFault::Portal),
            "{what}: {error:?}"
        );
    }
}

#[test]
fn a_web_page_with_an_error_status_stays_an_error_of_the_service() {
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
