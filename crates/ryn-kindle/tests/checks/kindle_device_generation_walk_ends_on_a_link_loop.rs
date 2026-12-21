//! The detection runs in a child process, so that the parent can
//! kill it and the runaway walk does not slow the other tests of this binary.

#![cfg(unix)]

use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

const CHILD_ENV: &str = "RYN_KINDLE_GENERATION_WALK_LINK_LOOP_CHILD";
const ROOT_ENV: &str = "RYN_KINDLE_GENERATION_WALK_LINK_LOOP_ROOT";
const TEST_NAME: &str = "sec_detect_ends_with_symlink_loop_in_documents";

/// A mount root with one volume `Kindle` that has `documents/`, `system/`, one book, and
/// two links in `documents/` to `documents/` itself.
fn make_volume() -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "ryn-hardening-sec-s32-0-{}-{}",
        std::process::id(),
        TEST_NAME
    ));
    let mount = root.join("Kindle");
    let documents = mount.join("documents");
    std::fs::create_dir_all(&documents).expect("create documents/");
    std::fs::create_dir_all(mount.join("system")).expect("create system/");
    std::fs::write(documents.join("Dune.mobi"), b"not a real book").expect("write a book");
    for name in ["a", "b"] {
        let link = documents.join(name);
        if std::fs::symlink_metadata(&link).is_err() {
            std::os::unix::fs::symlink(".", &link).expect("create a link to documents/");
        }
    }
    root
}

fn child_detect() {
    let root = PathBuf::from(std::env::var_os(ROOT_ENV).expect("the mount root"));
    let devices = ryn_kindle::detect(&root);
    assert_eq!(devices.len(), 1, "the volume Kindle must be detected once");
}

#[test]
fn sec_detect_ends_with_symlink_loop_in_documents() {
    if std::env::var_os(CHILD_ENV).is_some() {
        child_detect();
        return;
    }
    let root = make_volume();
    let exe = std::env::current_exe().expect("the path of the test binary");
    let mut child = Command::new(exe)
        .args([TEST_NAME, "--test-threads=1", "--nocapture"])
        .env(CHILD_ENV, "1")
        .env(ROOT_ENV, &root)
        .spawn()
        .expect("start the child test process");
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("wait for the child") {
            break status;
        }
        if start.elapsed() > Duration::from_secs(10) {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "Kindle detection did not end within 10 s: it follows the links \
                 documents/a -> . and documents/b -> . without end"
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(
        status.success(),
        "the detection of a Kindle with a link loop in documents/ failed: {status}"
    );
}
