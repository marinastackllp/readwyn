use super::*;

fn device() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let documents = root.path().join("documents");
    fs::create_dir_all(&documents).unwrap();
    fs::write(documents.join("Dune.mobi"), b"book").unwrap();
    fs::write(documents.join("Emma.mobi"), b"book").unwrap();
    (root, documents)
}

#[test]
fn a_walk_ends_at_the_error_of_a_listing() {
    let (root, documents) = device();
    let _fault = test_faults::fail_after_entries_of(&documents);
    assert_eq!(
        files_below(root.path(), &|_| true),
        ["documents/Dune.mobi", "documents/Emma.mobi"]
    );
    assert!(files_below_checked(root.path(), &|_| true).is_err());
}

#[test]
fn the_sweep_of_a_device_ends_at_the_error_of_a_listing() {
    let (root, documents) = device();
    let temp = documents.join(".Dune.mobi.99999999-1a.tmp");
    fs::write(&temp, b"half a book").unwrap();
    let hidden = root.path().join(".readwyn");
    fs::create_dir_all(&hidden).unwrap();
    let _fault = test_faults::fail_after_entries_of(&documents);
    let _fault_of_hidden = test_faults::fail_after_entries_of(&hidden);
    assert_eq!(sweep_device(root.path()), 1);
    assert!(!temp.exists());
}

#[test]
fn the_search_for_drives_ends_at_the_error_of_a_listing() {
    let (root, documents) = device();
    let _fault = test_faults::fail_after_entries_of(root.path());
    let found = crate::drives::mounts(&[root.path().to_owned()]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, documents);
}
