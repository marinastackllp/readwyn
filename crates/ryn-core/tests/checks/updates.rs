//! The notice of a new version through the Backend API (`docs/platforms/linux.md`, "Updates"): on
//! Linux the app reads the latest versions from readwyn.com; on macOS it makes no check.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::UpdateKind;
use ryn_api::calls::*;
use ryn_core::updates::LATEST_URL;
use ryn_http::{Method, Response};
use support::Env;

fn env_with_a_new_version() -> Env {
    let env = Env::new();
    env.http.on(
        Method::Get,
        LATEST_URL,
        Response::ok(
            r#"{"app": {"version": "999.0.0", "download": "https://readwyn.com/download"},
                "server": {"version": "999.0.0", "download": "https://readwyn.com/download"}}"#,
        ),
    );
    env
}

#[cfg(target_os = "macos")]
#[test]
fn the_mac_app_makes_no_check() {
    let env = env_with_a_new_version();
    assert!(env.core.update_notices().unwrap().is_empty());
    assert!(env.http.requests().is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn the_linux_app_says_when_a_new_version_is_out_until_later() {
    let env = env_with_a_new_version();
    let notices = env.core.update_notices().unwrap();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].kind, UpdateKind::App);
    assert_eq!(notices[0].title(), "Readwyn 999.0.0 is out");
    assert_eq!(notices[0].current, env!("CARGO_PKG_VERSION"));
    assert_eq!(env.http.requests_to(Method::Get, "readwyn.com").len(), 1);
    env.core.dismiss_update(UpdateKind::App, "999.0.0").unwrap();
    assert!(env.core.update_notices().unwrap().is_empty());
    // The core of the app has no server notice: the client adds it.
    assert_eq!(env.http.requests().len(), 1);
}

#[test]
fn later_is_a_setting_of_this_computer() {
    let mut env = env_with_a_new_version();
    env.core
        .dismiss_update(UpdateKind::Server, "999.0.0")
        .unwrap();
    env.restart();
    let settings = ryn_core::config::Settings::load(&env.paths);
    assert_eq!(
        settings
            .update_later
            .get(&UpdateKind::Server)
            .map(String::as_str),
        Some("999.0.0")
    );
}
