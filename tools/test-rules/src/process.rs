//! A process of its own for a test that changes a value of the whole process, such as the language
//! or `TZ`. nextest gives each test its own process. `cargo test` runs the tests of a binary as
//! threads of one process, so there the test runs again in a child process.

use std::process::Command;

const ALONE: &str = "RYN_TEST_ALONE";

/// The first line of the test: in the parent process, the test ends here with the result of its
/// child process.
#[macro_export]
macro_rules! own_process {
    () => {
        fn this_test() {}
        if $crate::process::ran_in_a_child(std::any::type_name_of_val(&this_test)) {
            return;
        }
    };
}

/// `function` is the type name of a function in the test, because a test that runs alone is on the
/// thread `main`, which does not have its name.
pub fn ran_in_a_child(function: &str) -> bool {
    if crate::cpu::process_per_test() || std::env::var_os(ALONE).is_some() {
        return false;
    }
    run(test_of(function));
    true
}

fn run(test: &str) {
    let program = std::env::current_exe().expect("the path of this test program");
    let out = Command::new(program)
        .args([test, "--exact", "--include-ignored", "--nocapture"])
        .env(ALONE, "1")
        .output()
        .expect("the test program starts again");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success(),
        "{test} failed in its own process:\n{text}"
    );
    assert!(
        text.contains("1 passed"),
        "the test program has no test {test}:\n{text}"
    );
}

/// `crate::module::test::this_test` gives `module::test`.
fn test_of(function: &str) -> &str {
    let path = function.split_once("::").map_or(function, |(_, path)| path);
    path.rsplit_once("::").map_or(path, |(test, _)| test)
}

#[cfg(test)]
#[path = "process_tests.rs"]
mod tests;
