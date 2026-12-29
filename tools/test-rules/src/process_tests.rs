use std::sync::atomic::{AtomicU32, Ordering};

static RUNS_OF_THIS_PROCESS: AtomicU32 = AtomicU32::new(0);

fn first_in_its_process() {
    assert_eq!(
        RUNS_OF_THIS_PROCESS.fetch_add(1, Ordering::Relaxed),
        0,
        "another test changed this process before"
    );
}

#[test]
#[ignore = "a child of a test: it needs a run without nextest"]
fn child_that_changes_its_process() {
    crate::own_process!();
    first_in_its_process();
}

#[test]
#[ignore = "a child of a test: it needs a run without nextest"]
fn child_that_changes_its_process_too() {
    crate::own_process!();
    first_in_its_process();
}

#[test]
fn tests_with_their_own_process_see_no_change_of_each_other_without_nextest() {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["process::tests::child_", "--ignored"])
        .env_remove("NEXTEST_EXECUTION_MODE")
        .env_remove(super::ALONE)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("2 passed"), "{text}");
}

#[test]
fn a_failure_in_the_child_process_fails_the_test_with_its_text() {
    if std::env::var_os(super::ALONE).is_some() {
        eprintln!("this text comes from the child");
        std::process::exit(3);
    }
    let test = "process::tests::a_failure_in_the_child_process_fails_the_test_with_its_text";
    let panic = std::panic::catch_unwind(|| super::run(test))
        .expect_err("the failure of the child process fails the test");
    let text = panic.downcast_ref::<String>().expect("a panic with a text");
    assert!(text.contains("this text comes from the child"), "{text}");
}
