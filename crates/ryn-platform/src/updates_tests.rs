use super::*;
use ryn_http::{FakeHttp, Method, Response};

const DAY: i64 = CHECK_EVERY;
const START: i64 = 1_800_000_000_000;

fn document(app: &str, server: &str) -> String {
    format!(
        r#"{{"app": {{"version": "{app}", "download": "https://readwyn.com/download/linux"}},
                "server": {{"version": "{server}", "download": "https://readwyn.com/download/server"}}}}"#
    )
}

struct Env {
    _dir: tempfile::TempDir,
    paths: Paths,
    http: FakeHttp,
}

fn env(body: &str) -> Env {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    // The start of the app makes the app folder; a write never makes it
    // (`config::replace_file`).
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let http = FakeHttp::new();
    http.on(
        Method::Get,
        LATEST_URL,
        Response::ok(body.as_bytes().to_vec()),
    );
    Env {
        _dir: dir,
        paths,
        http,
    }
}

impl Env {
    fn check(&self, at: i64, platform: Platform) -> Check<'_> {
        Check {
            http: &self.http,
            paths: &self.paths,
            now: Timestamp(at),
            platform,
            url: LATEST_URL.to_owned(),
            current: "0.1.0".to_owned(),
        }
    }

    fn notices(&self, at: i64) -> Vec<UpdateNotice> {
        self.check(at, Platform::Linux).notices(None)
    }
}

fn nas(version: &str, platform: &str) -> ServerVersion {
    ServerVersion {
        name: "Sid’s NAS".into(),
        version: version.into(),
        platform: platform.into(),
    }
}

#[test]
fn a_newer_app_has_a_notice_with_its_download_page() {
    let env = env(&document("0.2.0", "0.2.0"));
    assert_eq!(
        env.notices(START),
        vec![UpdateNotice {
            kind: UpdateKind::App,
            version: "0.2.0".into(),
            current: "0.1.0".into(),
            download: "https://readwyn.com/download/linux".into(),
            server_name: None,
        }]
    );
    let same = self::env(&document("0.1.0", "0.1.0"));
    assert!(same.notices(START).is_empty());
}

#[test]
fn the_check_sends_nothing_but_the_app_version() {
    let env = env(&document("0.2.0", "0.2.0"));
    env.check(START, Platform::Linux)
        .notices(Some(&nas("0.1.0", "linux")));
    let requests = env.http.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, Method::Get);
    assert_eq!(request.url, LATEST_URL);
    assert!(request.body.is_empty());
    assert!(request.query().is_empty());
    let names: Vec<&str> = request.headers.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["User-Agent", "Accept"]);
    assert_eq!(request.header_value("User-Agent"), Some("Readwyn/0.1.0"));
}

#[test]
fn macos_makes_no_request_and_has_no_notice() {
    let env = env(&document("0.2.0", "0.2.0"));
    let check = env.check(START, Platform::MacOs);
    assert!(check.notices(Some(&nas("0.1.0", "linux"))).is_empty());
    assert!(env.http.requests().is_empty());
}

#[test]
fn windows_makes_no_request_and_has_no_notice() {
    let env = env(&document("0.2.0", "0.2.0"));
    let check = env.check(START, Platform::Windows);
    assert!(check.notices(Some(&nas("0.1.0", "linux"))).is_empty());
    assert!(env.http.requests().is_empty());
}

#[test]
fn the_check_runs_at_most_once_a_day() {
    let env = env(&document("0.2.0", "0.2.0"));
    assert_eq!(env.notices(START).len(), 1);
    // Within the day, the notice comes from the last document.
    assert_eq!(env.notices(START + DAY - 1).len(), 1);
    assert_eq!(env.http.requests().len(), 1);
    assert_eq!(env.notices(START + DAY).len(), 1);
    assert_eq!(env.http.requests().len(), 2);
    // A clock that went back more than a day checks again.
    env.notices(START - DAY);
    assert_eq!(env.http.requests().len(), 3);
}

#[test]
fn a_failed_check_keeps_the_last_document_and_tries_again_in_an_hour() {
    let env = env(&document("0.2.0", "0.2.0"));
    assert_eq!(env.notices(START).len(), 1);
    // readwyn.com answers with an error: the last document stays for a day.
    let broken = FakeHttp::new();
    broken.on(Method::Get, LATEST_URL, Response::new(500, "oops"));
    let check = Check {
        http: &broken,
        ..env.check(START + DAY, Platform::Linux)
    };
    assert_eq!(check.notices(None).len(), 1);
    // No network: the next try is in an hour, not in a day.
    struct Offline;
    impl HttpClient for Offline {
        fn send(&self, _: &Request) -> Result<ryn_http::Response, ryn_http::HttpError> {
            Err(ryn_http::HttpError::Transport("offline".into()))
        }
    }
    let offline = Check {
        http: &Offline,
        ..env.check(START + 2 * DAY, Platform::Linux)
    };
    assert_eq!(offline.notices(None).len(), 1);
    env.notices(START + 2 * DAY + RETRY_AFTER - 1);
    assert_eq!(env.http.requests().len(), 1);
    env.notices(START + 2 * DAY + RETRY_AFTER);
    assert_eq!(env.http.requests().len(), 2);
}

/// A check without network leaves the file of the last check as it was: the next start of
/// the app tries again at once (`docs/storage.md`, "Faults of the computer").
#[test]
fn a_check_without_network_leaves_the_file_as_it_was() {
    let env = env(&document("0.2.0", "0.2.0"));
    assert_eq!(env.notices(START).len(), 1);
    let file = env.paths.cache_root.join(CHECK_FILE);
    let before = std::fs::read(&file).unwrap();
    struct Offline;
    impl HttpClient for Offline {
        fn send(&self, _: &Request) -> Result<ryn_http::Response, ryn_http::HttpError> {
            Err(ryn_http::HttpError::Transport("offline".into()))
        }
    }
    let offline = Check {
        http: &Offline,
        ..env.check(START + 2 * DAY, Platform::Linux)
    };
    assert_eq!(offline.notices(None).len(), 1);
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

#[test]
fn later_hides_the_notice_until_the_next_version() {
    let env = env(&document("0.2.0", "0.2.0"));
    assert_eq!(env.notices(START).len(), 1);
    dismiss(&env.paths, UpdateKind::App, "0.2.0").unwrap();
    assert!(env.notices(START).is_empty());
    // The settings of this computer keep it.
    assert_eq!(
        Settings::load(&env.paths)
            .update_later
            .get(&UpdateKind::App),
        Some(&"0.2.0".to_owned())
    );
    let next = self::env(&document("0.3.0", "0.2.0"));
    dismiss(&next.paths, UpdateKind::App, "0.2.0").unwrap();
    assert_eq!(next.notices(START)[0].version, "0.3.0");
}

#[test]
fn a_linux_server_with_an_older_version_has_its_own_notice_after_the_app() {
    let env = env(&document("0.2.0", "0.2.0"));
    let check = env.check(START, Platform::Linux);
    let notices = check.notices(Some(&nas("0.1.0", "linux")));
    assert_eq!(
        notices.iter().map(|n| n.kind).collect::<Vec<_>>(),
        [UpdateKind::App, UpdateKind::Server]
    );
    assert_eq!(
        notices[1],
        UpdateNotice {
            kind: UpdateKind::Server,
            version: "0.2.0".into(),
            current: "0.1.0".into(),
            download: "https://readwyn.com/download/server".into(),
            server_name: Some("Sid’s NAS".into()),
        }
    );
    // A Mac server and a server with the new version have none.
    for server in [nas("0.1.0", "macos"), nas("0.2.0", "linux")] {
        let notices = check.notices(Some(&server));
        assert!(
            notices.iter().all(|n| n.kind == UpdateKind::App),
            "{server:?}"
        );
    }
    dismiss(&env.paths, UpdateKind::Server, "0.2.0").unwrap();
    assert_eq!(check.notices(Some(&nas("0.1.0", "linux"))).len(), 1);
}

#[test]
fn a_release_without_a_web_download_page_has_no_notice() {
    let env = env(
        r#"{"app": {"version": "0.2.0", "download": "file:///etc/passwd"},
                "server": {"version": "0.2", "download": "https://readwyn.com/download"}}"#,
    );
    assert!(
        env.check(START, Platform::Linux)
            .notices(Some(&nas("0.1.0", "linux")))
            .is_empty()
    );
    // A document with only one part, or with a field more, still reads.
    let one = self::env(
        r#"{"app": {"version": "0.2.0", "download": "https://readwyn.com/download", "notes": "x"}}"#,
    );
    assert_eq!(one.notices(START).len(), 1);
}

/// A notice of a release whose download page is `download`, with the document at `url`.
fn notice_count(url: &str, download: &str) -> usize {
    let body = format!(r#"{{"app": {{"version": "0.2.0", "download": "{download}"}}}}"#);
    let mut env = env(&body);
    env.http = FakeHttp::new();
    env.http
        .on(Method::Get, url, Response::ok(body.as_bytes().to_vec()));
    let check = Check {
        url: url.to_owned(),
        ..env.check(START, Platform::Linux)
    };
    check.notices(None).len()
}

#[test]
fn sec_a_download_page_off_readwyn_com_has_no_notice() {
    for download in [
        "https://readwyn.com/download",
        "https://downloads.readwyn.com/linux/readwyn.deb",
        "https://READWYN.com/download",
    ] {
        assert_eq!(notice_count(LATEST_URL, download), 1, "{download}");
    }
    for download in [
        "http://readwyn.com/download",
        "https://readwyn.com.example.test/download",
        "https://example.test/readwyn.com",
        "https://readwyn.com@example.test/download",
        "https://user@readwyn.com/download",
        "https://readwyn.com:8443/download",
        "https://example.test\\.readwyn.com/download",
        "https://example%2etest.readwyn.com/download",
        "https://notreadwyn.com/download",
        "https://.readwyn.com/download",
        "https://a..readwyn.com/download",
        "https:///download",
    ] {
        assert_eq!(notice_count(LATEST_URL, download), 0, "{download}");
    }
}

#[test]
fn the_document_of_the_override_can_name_another_https_download_page() {
    let url = "http://192.168.64.1:8000/linux/latest.json";
    assert_eq!(notice_count(url, "https://example.test/download"), 1);
    assert_eq!(notice_count(url, "http://example.test/download"), 0);
}

/// The web page of a portal is a fault of the network, not an answer: the file of the last
/// check stays as it was, and the next start tries again (`docs/storage.md`, "Faults of
/// the network").
#[test]
fn the_page_of_a_portal_leaves_the_file_as_it_was() {
    let env = env(&document("0.2.0", "0.2.0"));
    assert_eq!(env.notices(START).len(), 1);
    let file = env.paths.cache_root.join(CHECK_FILE);
    let before = std::fs::read(&file).unwrap();
    let portal = FakeHttp::new();
    portal.on(
        Method::Get,
        LATEST_URL,
        Response::ok(b"<!DOCTYPE html><html><body>Sign in</body></html>".to_vec()),
    );
    let behind_a_portal = Check {
        http: &portal,
        ..env.check(START + 2 * DAY, Platform::Linux)
    };
    assert_eq!(behind_a_portal.notices(None).len(), 1);
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

/// A first check behind a portal writes no file: the next start tries again at once.
#[test]
fn a_first_check_behind_a_portal_writes_no_file() {
    let env = env("<html><body>Sign in</body></html>");
    assert!(env.notices(START).is_empty());
    assert!(!env.paths.cache_root.join(CHECK_FILE).exists());
}
