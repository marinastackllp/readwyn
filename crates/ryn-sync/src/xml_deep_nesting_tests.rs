//! A deeply nested XML answer of the sync service must not overflow
//! the stack in `parse`, `Element::find`, or the drop of the tree.
//!
//! A stack overflow aborts the whole process, so the test runs the work in a child
//! process (this test binary again, filtered to this test) and checks its exit status.

use super::*;

const CHILD_ENV: &str = "RYN_XML_DEEP_NESTING_CHILD";
const DEPTH: usize = 200_000;

fn deep_document() -> String {
    let mut doc = String::with_capacity(DEPTH * 7 + 16);
    for _ in 0..DEPTH {
        doc.push_str("<a>");
    }
    for _ in 0..DEPTH {
        doc.push_str("</a>");
    }
    doc
}

/// The work of the child: what `goodreads.rs` does with an answer.
fn child_work() {
    let doc = deep_document();
    match parse(&doc) {
        Ok(root) => {
            let found = root.find("user").is_some();
            assert!(!found);
            drop(root);
        }
        Err(_) => {
            // A depth limit that rejects the document is a safe behavior.
        }
    }
}

#[test]
fn sec_deeply_nested_xml_does_not_overflow_the_stack() {
    if std::env::var_os(CHILD_ENV).is_some() {
        child_work();
        return;
    }

    let module = module_path!();
    let without_crate = module
        .split_once("::")
        .map(|(_, rest)| rest)
        .unwrap_or(module);
    let test_name = format!("{without_crate}::sec_deeply_nested_xml_does_not_overflow_the_stack");

    let exe = std::env::current_exe().expect("current test executable");
    let mut child = std::process::Command::new(exe)
        .arg(&test_name)
        .arg("--exact")
        .arg("--nocapture")
        .arg("--test-threads=1")
        .env(CHILD_ENV, "1")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn the child test process");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    let status = loop {
        match child.try_wait().expect("wait for the child") {
            Some(status) => break status,
            None => {
                if std::time::Instant::now() > deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("the child test process did not end within 120 s");
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    };

    let mut stderr = String::new();
    if let Some(mut pipe) = child.stderr.take() {
        use std::io::Read;
        let _ = pipe.read_to_string(&mut stderr);
    }

    assert!(
        status.success(),
        "parsing and searching XML nested {DEPTH} levels deep ended the process \
         (status {status:?}); a stack overflow aborts the app or the Readwyn server. \
         stderr: {}",
        stderr
            .chars()
            .rev()
            .take(2000)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>()
    );
}
