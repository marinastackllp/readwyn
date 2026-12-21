//! A stack overflow aborts the whole test process, so the test of deep nesting runs the
//! call in a child process: the same test binary, with an environment variable that turns
//! the child test on. The parent test fails if the child does not exit with success.

use std::process::Command;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use ryn_http::{FakeHttp, Method, Response};
use ryn_sync::{Credentials, DeveloperKey, GoodreadsService, SyncService};

const BASE: &str = "https://www.goodreads.com";
const CHILD_ENV: &str = "RYN_GOODREADS_NESTED_AUTH_USER_RESPONSE_CHILD";
/// The nesting depth of the hostile response. The body is 7 bytes for each level (1.4 MB).
const DEPTH: usize = 200_000;

fn service(fake: &Arc<FakeHttp>) -> GoodreadsService {
    let key = DeveloperKey {
        key: "test-key".to_owned(),
        secret: "test-secret".to_owned(),
    };
    GoodreadsService::new(fake.clone(), key)
}

fn credentials() -> Credentials {
    Credentials {
        token: "test-token".to_owned(),
        secret: "test-token-secret".to_owned(),
    }
}

fn deeply_nested(depth: usize) -> Vec<u8> {
    let mut body = Vec::with_capacity(depth * 7);
    for _ in 0..depth {
        body.extend_from_slice(b"<a>");
    }
    for _ in 0..depth {
        body.extend_from_slice(b"</a>");
    }
    body
}

/// The child part. It does nothing unless the parent test sets `CHILD_ENV`.
#[test]
fn fuzz_deeply_nested_auth_user_response_child() {
    if std::env::var_os(CHILD_ENV).is_none() {
        return;
    }
    // A thread with a known stack size, so the result does not depend on RUST_MIN_STACK.
    let handle = std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(|| {
            let fake = Arc::new(FakeHttp::new());
            fake.on(
                Method::Get,
                &format!("{BASE}/api/auth_user"),
                Response::ok(deeply_nested(DEPTH)),
            );
            service(&fake).fetch_library(&credentials()).is_err()
        })
        .unwrap();
    let is_err = handle.join().unwrap();
    assert!(
        is_err,
        "a response nested {DEPTH} levels deep has no user id"
    );
}

/// A Goodreads response body (here `/api/auth_user`) nested 200,000 elements deep must
/// give an error. `xml::parse` builds the tree with a loop, but `Element::find` and the
/// drop of `Element` recurse once for each level, so without the depth limit the call
/// overflows the stack and aborts the process.
#[test]
fn fuzz_deeply_nested_auth_user_response_is_an_error_not_a_stack_overflow() {
    let module = module_path!();
    let module = module.split_once("::").map_or(module, |(_, rest)| rest);
    let name = format!("{module}::fuzz_deeply_nested_auth_user_response_child");
    let exe = std::env::current_exe().unwrap();
    let child = Command::new(exe)
        .args([name.as_str(), "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD_ENV, "1")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    let output = rx
        .recv_timeout(Duration::from_secs(60))
        .expect("the child test did not finish in 60 s")
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "the child test failed ({}): a deeply nested response crashed the process\n\
         stdout:\n{stdout}\nstderr:\n{stderr}",
        output.status
    );
    assert!(
        stdout.contains("1 passed"),
        "the child test did not run (filter `{name}`)\nstdout:\n{stdout}"
    );
}

/// Many open elements that never close stay on the flat stack of `xml::parse`, so they
/// give an error and no crash. This guards the error path of the depth limit.
#[test]
fn fuzz_unclosed_elements_in_auth_user_response_are_an_error() {
    let fake = Arc::new(FakeHttp::new());
    let mut body = Vec::new();
    for _ in 0..10_000 {
        body.extend_from_slice(b"<user id=\"1\">");
    }
    fake.on(
        Method::Get,
        &format!("{BASE}/api/auth_user"),
        Response::ok(body),
    );
    let result = service(&fake).fetch_library(&credentials());
    assert!(result.is_err());
}
