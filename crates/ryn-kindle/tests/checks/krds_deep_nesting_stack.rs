//! The parse runs in a child process, so that the abort does not end the other
//! tests of this binary.

use std::process::Command;
use std::time::{Duration, Instant};

const CHILD_ENV: &str = "RYN_KRDS_DEEP_NESTING_STACK_CHILD";

/// A KRDS file: the signature, the version 1, one entry, and then `levels` objects with
/// an empty name, each inside the one before it.
fn nested_krds(levels: usize) -> Vec<u8> {
    let mut data = vec![0, 0, 0, 0, 0, 0x1A, 0xB1, 0x26];
    data.push(0x02);
    data.extend_from_slice(&1i64.to_be_bytes());
    data.push(0x01);
    data.extend_from_slice(&1i32.to_be_bytes());
    data.reserve(levels * 4);
    for _ in 0..levels {
        data.extend_from_slice(&[0xFE, 0x00, 0x00, 0x00]);
    }
    data
}

fn child_parse() {
    let data = nested_krds(1_000_000);
    let result = std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(move || ryn_kindle::krds::parse(&data).is_none())
        .expect("spawn the parse thread")
        .join()
        .expect("the parse thread panicked");
    assert!(result, "a damaged, deeply nested KRDS file must give None");
}

#[test]
fn sec_krds_deep_nesting_returns_none_without_stack_overflow() {
    if std::env::var_os(CHILD_ENV).is_some() {
        child_parse();
        return;
    }
    let exe = std::env::current_exe().expect("the path of the test binary");
    let mut child = Command::new(exe)
        .args([
            "sec_krds_deep_nesting_returns_none_without_stack_overflow",
            "--test-threads=1",
            "--nocapture",
        ])
        .env(CHILD_ENV, "1")
        .spawn()
        .expect("start the child test process");
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("wait for the child") {
            break status;
        }
        if start.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            panic!("the parse of a deeply nested KRDS file did not end within 60 s");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(
        status.success(),
        "the parse of a deeply nested KRDS file crashed the process ({status:?}); \
         a stack overflow aborts the app or the server"
    );
}
