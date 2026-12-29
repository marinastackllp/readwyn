#![cfg(unix)]

use std::fs;
use std::time::Duration;

#[test]
fn sec_detect_returns_on_symlink_loop_in_documents() {
    let volumes = tempfile::tempdir().unwrap();
    let mount = volumes.path().join("Kindle");
    let documents = mount.join("documents");
    fs::create_dir_all(&documents).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(documents.join("Book.azw3"), b"not a real book").unwrap();
    for name in ["a", "b", "c"] {
        std::os::unix::fs::symlink(".", documents.join(name)).unwrap();
    }
    let roots = vec![volumes.path().to_owned()];
    let found = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "the detection of a Kindle with links to their own folder",
        move || ryn_kindle::detect_in(&roots),
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].mount, mount);
}
