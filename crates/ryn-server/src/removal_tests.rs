use super::*;
use std::fs;
use std::sync::mpsc;

#[test]
fn sec_a_folder_leaves_its_path_at_once_and_its_files_go_later() {
    let base = tempfile::tempdir().unwrap();
    let folder = base.path().join("copy");
    fs::create_dir_all(folder.join("documents")).unwrap();
    fs::write(folder.join("documents").join("Book.txt"), b"text").unwrap();
    let (go, wait) = mpsc::channel();

    let removal = remove_after(&folder, move || wait.recv().unwrap()).unwrap();

    assert!(!folder.exists());
    let moved: Vec<_> = fs::read_dir(base.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert!(moved[0].join("documents").join("Book.txt").exists());
    assert!(is_moved(&moved[0].file_name().unwrap().to_string_lossy()));

    go.send(()).unwrap();
    removal.join().unwrap();
    assert_eq!(fs::read_dir(base.path()).unwrap().count(), 0);
}

#[test]
fn a_missing_folder_is_no_error() {
    let base = tempfile::tempdir().unwrap();
    remove_later(&base.path().join("nothing"));
    assert_eq!(fs::read_dir(base.path()).unwrap().count(), 0);
}
