use std::process::Command;

use ryn_core::access::sandboxed;

const CHILD: &str = "RYN_ACCESS_SANDBOX_AND_BOOKMARKS_CHILD";

fn test_name(function: &str) -> String {
    match module_path!().split_once("::") {
        Some((_, module)) => format!("{module}::{function}"),
        None => function.to_owned(),
    }
}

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

#[cfg(target_os = "macos")]
mod bookmarks {
    use ryn_api::FolderUse;
    use ryn_core::access::{Bookmarks, SystemBookmarks};

    #[test]
    fn mut_a_bookmark_that_does_not_resolve_opens_nothing() {
        assert_eq!(SystemBookmarks.open(b"not a bookmark", &[]), None);
        assert_eq!(SystemBookmarks.open(&[], &[]), None);
    }

    #[test]
    fn mut_a_system_bookmark_opens_its_folder() {
        for with in [FolderUse::Read, FolderUse::ReadWrite] {
            let dir = tempfile::tempdir().unwrap();
            let bookmark = SystemBookmarks.create(dir.path(), with).unwrap();
            assert!(bookmark.len() > 1, "a bookmark has content ({with:?})");
            let opened = SystemBookmarks
                .open(&bookmark, &[])
                .expect("the bookmark of a folder that exists opens");
            assert_eq!(
                std::fs::canonicalize(&opened.folder).unwrap(),
                std::fs::canonicalize(dir.path()).unwrap()
            );
            assert!(
                !opened.stale,
                "a new bookmark of a folder that did not move is not stale ({with:?})"
            );
        }
    }
}
