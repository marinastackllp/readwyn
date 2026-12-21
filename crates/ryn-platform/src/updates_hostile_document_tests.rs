//! A hostile update document (`docs/security.md`, "Outbound connections"): the notice shows
//! the version as the app reads it, a download page with markup gives no notice, and a
//! document of another shape gives none.

use super::*;
use ryn_http::{FakeHttp, Method, Response};

const START: i64 = 1_800_000_000_000;

fn notices(body: &str) -> Vec<UpdateNotice> {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let http = FakeHttp::new();
    http.on(
        Method::Get,
        LATEST_URL,
        Response::ok(body.as_bytes().to_vec()),
    );
    Check {
        http: &http,
        paths: &paths,
        now: Timestamp(START),
        platform: Platform::Linux,
        url: LATEST_URL.to_owned(),
        current: "0.1.0".to_owned(),
    }
    .notices(None)
}

#[test]
fn sec_the_version_of_a_notice_is_the_version_as_the_app_reads_it() {
    let padded = format!("{}9.9.9", "0".repeat(10_000));
    for version in ["\\u0085\\t 9.9.9 \\r\\n\\u000b", padded.as_str()] {
        let body = format!(
            r#"{{"app": {{"version": "{version}", "download": "https://readwyn.com/linux/"}}}}"#
        );
        let found = notices(&body);
        assert_eq!(found.len(), 1, "{version:?}");
        assert_eq!(found[0].version, "9.9.9");
    }
}

#[test]
fn sec_a_download_page_with_markup_has_no_notice() {
    let body = r#"{"app":{"version":"9.9.9","download":"https://readwyn.com/linux/\"><script>alert(1)</script>"}}"#;
    assert!(notices(body).is_empty());
    let body = r#"{"app":{"version":"9.9.9","download":"https://readwyn.com/linux/a b"}}"#;
    assert!(notices(body).is_empty());
}

#[test]
fn sec_a_document_of_another_shape_has_no_notice() {
    assert!(
        notices(r#"[{"version":"9.9.9","download":"https://readwyn.com/linux/"},null]"#).is_empty()
    );
    assert!(notices(r#"{"app":["9.9.9","https://readwyn.com/linux/"]}"#).is_empty());
    assert_eq!(
        notices(
            r#"{"app":{"version":"9.9.9","download":"https://readwyn.com/linux/"},"server":null}"#
        )
        .len(),
        1
    );
}

/// A document over `DOCUMENT_BYTES` (a valid release with a download page of megabytes)
/// gives no notice, and no part of it goes into the check file.
#[test]
fn sec_a_document_over_its_limit_has_no_notice_and_stays_out_of_the_check_file() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let page = format!("https://readwyn.com/linux/{}", "a".repeat(1 << 20));
    let body = format!(r#"{{"app":{{"version":"9.9.9","download":"{page}"}}}}"#);
    let http = FakeHttp::new();
    http.on(Method::Get, LATEST_URL, Response::ok(body.into_bytes()));
    let check = Check {
        http: &http,
        paths: &paths,
        now: Timestamp(START),
        platform: Platform::Linux,
        url: LATEST_URL.to_owned(),
        current: "0.1.0".to_owned(),
    };
    assert!(check.notices(None).is_empty());
    let kept = std::fs::metadata(paths.cache_root.join(CHECK_FILE))
        .map(|m| m.len())
        .unwrap_or(0);
    assert!(kept < 4096, "the check file has {kept} bytes");
    let requests = http.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].limit, DOCUMENT_BYTES);
}
