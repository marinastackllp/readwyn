use super::*;

// The tests change a variable of the process. nextest runs each test in its own process;
// under `cargo test` they hold one lock.
static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn with_require_all<T>(value: Option<&str>, f: impl FnOnce() -> T) -> T {
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: the lock above keeps the other tests of this binary from reading the
    // environment at the same time.
    unsafe {
        match value {
            Some(v) => std::env::set_var(REQUIRE_ALL, v),
            None => std::env::remove_var(REQUIRE_ALL),
        }
    }
    let out = f();
    unsafe { std::env::remove_var(REQUIRE_ALL) };
    out
}

#[test]
fn a_skip_without_the_variable_returns() {
    with_require_all(None, || skip("7zz is missing"));
    with_require_all(Some(""), || skip("7zz is missing"));
    with_require_all(Some("0"), || skip("7zz is missing"));
}

#[test]
fn a_skip_with_the_variable_fails_the_test() {
    let result = with_require_all(Some("1"), || {
        std::panic::catch_unwind(|| skip("7zz is missing"))
    });
    let Err(payload) = result else {
        panic!("the skip returned although RYN_REQUIRE_ALL is set");
    };
    let message = payload
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default();
    assert!(message.contains("7zz is missing"), "{message}");
    assert!(message.contains(REQUIRE_ALL), "{message}");
}

#[test]
fn the_skip_line_is_a_skip_line_of_the_log_rule() {
    assert!(log::is_skip_line(&format!("{SKIP_PREFIX}7zz is missing")));
}
