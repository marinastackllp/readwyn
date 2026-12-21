//! An imported comic whose blob is a named pipe (a library folder that another device
//! wrote) keeps no page count, and the import does not
//! wait for a writer of the pipe (`docs/security.md`, "Local storage").

use super::*;

#[test]
fn a_comic_blob_that_is_a_named_pipe_is_not_scanned_and_does_not_wait() {
    let home = tempfile::tempdir().unwrap();
    let data = home.path().join("data");
    let store = ryn_store::Store::open(
        &data,
        &home.path().join("index.db"),
        Arc::new(ryn_store::SystemClock),
        "me",
    )
    .unwrap();
    let blob: ryn_store::BlobRef = format!("{}.cbz", "7a".repeat(32)).parse().unwrap();
    let path = store.blobs().path(&blob);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let status = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap();
    assert!(status.success());
    let store = StoreLock::new(store);
    let comics = home.path().join("comics");
    count_comic_pages(
        &store,
        ryn_api::BookId(1),
        Format::Cbz,
        &blob,
        &comics,
        &unreached(),
    )
    .unwrap();
    assert!(!comics.join(format!("{}.json", blob.hash)).exists());
}

/// The calls of the job thread into the other areas: the check of the blob ends the count
/// before each of them.
fn unreached() -> Hooks {
    Hooks {
        spine: |_, _| unreachable!(),
        spine_event: |_, _, _| unreachable!(),
        keep_comic_in: |_, _, _, _| unreachable!(),
        detail: |_, _| unreachable!(),
    }
}
