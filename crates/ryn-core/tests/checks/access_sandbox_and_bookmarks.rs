use std::path::PathBuf;
use std::process::Command;

use ryn_api::FolderUse;
use ryn_core::access::{Bookmarks, SystemBookmarks, sandboxed};

const CHILD: &str = "RYN_ACCESS_SANDBOX_AND_BOOKMARKS_CHILD";

/// The name of a test of this module, as libtest filters it: the module path without
/// the crate name.
fn test_name(function: &str) -> String {
    match module_path!().split_once("::") {
        Some((_, module)) => format!("{module}::{function}"),
        None => function.to_owned(),
    }
}

fn unique_folder(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "ryn-hardening-m28-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// macOS sets `APP_SANDBOX_CONTAINER_ID` in a sandboxed process: there, `sandboxed` is
/// true. Linux has no App Sandbox. The test runs itself again in a child process with
/// the variable, so that no other test of this process sees it.
#[test]
fn mut_sandboxed_follows_the_container_variable() {
    if std::env::var_os(CHILD).is_some() {
        assert_eq!(sandboxed(), cfg!(target_os = "macos"));
        return;
    }
    if std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_none() {
        assert!(!sandboxed());
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .arg("--exact")
        .arg(test_name("mut_sandboxed_follows_the_container_variable"))
        .arg("--test-threads=1")
        .arg("--nocapture")
        .env(CHILD, "1")
        .env("APP_SANDBOX_CONTAINER_ID", "com.readwyn.Readwyn")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "the child failed:\n{stdout}\n{stderr}"
    );
    assert!(
        stdout.contains("1 passed"),
        "the child ran no test:\n{stdout}\n{stderr}"
    );
}

#[test]
fn mut_a_bookmark_that_does_not_resolve_opens_nothing() {
    assert_eq!(SystemBookmarks.open(b"not a bookmark"), None);
    assert_eq!(SystemBookmarks.open(&[]), None);
}

/// A bookmark of macOS opens its own folder again, a read-only one and a read-write one.
/// Outside the App Sandbox, macOS makes and resolves security-scoped bookmarks too.
#[cfg(target_os = "macos")]
#[test]
fn mut_a_system_bookmark_opens_its_folder() {
    for with in [FolderUse::Read, FolderUse::ReadWrite] {
        let dir = unique_folder("bookmark");
        let bookmark = SystemBookmarks.create(&dir, with).unwrap();
        assert!(bookmark.len() > 1, "a bookmark has content ({with:?})");
        let opened = SystemBookmarks
            .open(&bookmark)
            .expect("the bookmark of a folder that exists opens");
        assert_eq!(
            std::fs::canonicalize(&opened.folder).unwrap(),
            std::fs::canonicalize(&dir).unwrap()
        );
        assert!(
            !opened.stale,
            "a new bookmark of a folder that did not move is not stale ({with:?})"
        );
    }
}

/// Linux has no security-scoped bookmarks: `create` refuses.
#[cfg(not(target_os = "macos"))]
#[test]
fn mut_this_system_makes_no_bookmark() {
    let dir = unique_folder("bookmark");
    assert!(SystemBookmarks.create(&dir, FolderUse::Read).is_err());
}
