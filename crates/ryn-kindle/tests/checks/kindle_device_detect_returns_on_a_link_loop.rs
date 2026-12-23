#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn sec_detect_returns_on_symlink_loop_in_documents() {
    let base = std::env::temp_dir().join(format!(
        "ryn-kindle-sec-s26-2-{}-symlink-loop",
        std::process::id()
    ));
    let volumes = base.join("Volumes");
    let mount = volumes.join("Kindle");
    let documents = mount.join("documents");
    fs::create_dir_all(&documents).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), b"Kindle 5.16.2\n").unwrap();
    fs::write(documents.join("Book.azw3"), b"not a real book").unwrap();

    let links: Vec<PathBuf> = ["a", "b", "c"].iter().map(|n| documents.join(n)).collect();
    for link in &links {
        if fs::symlink_metadata(link).is_err() {
            symlink(".", link).unwrap();
        }
    }

    let (tx, rx) = mpsc::channel();
    let roots = vec![volumes.clone()];
    std::thread::spawn(move || {
        let found = ryn_kindle::detect_in(&roots);
        let _ = tx.send(found);
    });
    let result = rx.recv_timeout(Duration::from_secs(10));

    // Break the loop before the assertion, so that a walk that still runs ends.
    for link in &links {
        let _ = fs::remove_file(link);
    }

    let found = result.expect(
        "ryn_kindle::detect_in did not return within 10 s: the walk of documents/ follows \
         symbolic links without a visited set or a depth limit",
    );
    assert_eq!(found.len(), 1, "the Kindle must still be found: {found:?}");
    assert_eq!(found[0].mount, mount);
}
