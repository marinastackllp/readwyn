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
fn a_test_with_its_own_process_sees_no_change_of_another_test() {
    crate::own_process!();
    first_in_its_process();
}

#[test]
fn a_second_test_with_its_own_process_sees_no_change_either() {
    crate::own_process!();
    first_in_its_process();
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
