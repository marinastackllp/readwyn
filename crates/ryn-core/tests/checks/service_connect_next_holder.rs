//! A connection of a reading service that waits for the browser while the process that holds
//! the libraries changes: the command host stops after its idle time, or the app takes over.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::ServiceKey;
use ryn_api::calls::*;
use ryn_http::{Method, Response};
use ryn_store::StepClock;
use ryn_text::text;
use support::{Env, START};

const GR: &str = "https://www.goodreads.com";
const HOUR: i64 = 3_600_000;

/// A home whose core started a connection to Goodreads.
fn started() -> Env {
    let env = Env::new();
    for (method, path, token) in [
        (Method::Get, "request_token", "req"),
        (Method::Post, "access_token", "user"),
    ] {
        env.http.on(
            method,
            &format!("{GR}/oauth/{path}"),
            Response::ok(format!(
                "oauth_token={token}-token&oauth_token_secret={token}-secret"
            )),
        );
    }
    env.core.begin_connect("goodreads").unwrap();
    env
}

/// The next holder of the libraries, `after` milliseconds after the start of the connection.
fn next_holder(env: &mut Env, after: i64) {
    env.core = Env::core_with_clock(
        &env.paths,
        &env.http,
        &env.secrets,
        &env.dictionaries,
        StepClock::at(START + after, 1000),
    );
}

fn connected(env: &Env) -> bool {
    env.core.services().unwrap()[0].connected
}

fn assert_no_start(env: &Env) {
    let error = env.core.finish_connect("goodreads").unwrap_err();
    assert_eq!(
        error.message,
        text!("core-connect-account-first", service = "Goodreads")
    );
    assert!(!connected(env));
}

#[test]
fn the_next_holder_of_the_libraries_finishes_a_started_connection() {
    let mut env = started();
    next_holder(&mut env, HOUR);
    assert!(!connected(&env));
    env.core.finish_connect("goodreads").unwrap();
    assert!(connected(&env));
    // The connection is finished once: a second finish asks Goodreads nothing.
    let requests = env.http.requests().len();
    env.core.finish_connect("goodreads").unwrap();
    assert_eq!(env.http.requests().len(), requests);
}

#[test]
fn a_disconnect_or_another_developer_key_ends_a_started_connection() {
    let key = ServiceKey {
        key: "other-key".into(),
        secret: "other-secret".into(),
    };
    let ends: [&dyn Fn(&Env); 2] = [
        &|env| env.core.disconnect_service("goodreads").unwrap(),
        &|env| env.core.set_service_key("goodreads", &key).unwrap(),
    ];
    for end in ends {
        let mut env = started();
        next_holder(&mut env, HOUR);
        end(&env);
        assert_no_start(&env);
    }
}

#[test]
fn a_started_connection_ends_after_a_day() {
    let mut env = started();
    next_holder(&mut env, 25 * HOUR);
    assert_no_start(&env);
}
