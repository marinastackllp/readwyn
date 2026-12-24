use std::process::{Command, Stdio};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

#[test]
fn the_report_of_a_deadlock_leaves_a_test_whose_output_is_captured() {
    let dir = tempfile::tempdir().expect("dir");
    let report = dir.path().join("stderr");
    let mut child = Command::new(std::env::current_exe().expect("the test binary"))
        .args(["--exact", "--ignored", "--test-threads=1"])
        .arg("deadlock::tests::two_threads_that_wait_for_each_other")
        .env_remove("RUST_TEST_NOCAPTURE")
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(&report).expect("a file"))
        .spawn()
        .expect("the test binary runs");
    let deadline = Instant::now() + Duration::from_secs(50);
    let status = loop {
        if let Some(status) = child.try_wait().expect("the state of the child") {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the check found no deadlock in 50 s");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let report = String::from_utf8_lossy(&std::fs::read(&report).expect("the report")).into_owned();
    assert!(!status.success(), "{status}: {report}");
    assert!(
        report.contains("deadlock check: 1 cycles of locks"),
        "{status}: {report}"
    );
    assert_eq!(report.matches("\nthread ").count(), 2, "{report}");
}

#[test]
#[ignore = "a child of a test: it ends in a deadlock"]
fn two_threads_that_wait_for_each_other() {
    super::start();
    let locks = Arc::new((Mutex::new(()), Mutex::new(())));
    let both_hold_one = Arc::new(Barrier::new(2));
    let other = std::thread::spawn({
        let (locks, both_hold_one) = (locks.clone(), both_hold_one.clone());
        move || {
            let _second = locks.1.lock();
            both_hold_one.wait();
            let _first = locks.0.lock();
        }
    });
    let _first = locks.0.lock();
    both_hold_one.wait();
    let _second = locks.1.lock();
    let _ = other.join();
}
