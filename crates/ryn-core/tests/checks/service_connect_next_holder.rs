use crate::support::{Env, START};
use ryn_api::ServiceKey;
use ryn_api::calls::*;
use ryn_store::StepClock;
use ryn_text::text;

const HOUR: i64 = 3_600_000;

fn started() -> Env {
    let env = Env::new();
    env.on_goodreads();
    env.core.begin_connect("goodreads").unwrap();
    env
}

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
