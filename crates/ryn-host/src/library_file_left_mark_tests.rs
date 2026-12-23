//! The retry of a removal of the import mark that failed goes only into the folder of its own
//! library (`remove_left_mark`).

use super::*;

/// A library whose folder was away when its import ended: the removal of its mark failed.
fn left(name: &str) -> (tempfile::TempDir, PathBuf, LibraryId) {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("Calibre");
    let id = LibraryId(name.into());
    remove_import_mark(&folder, &id).unwrap_err();
    fs::create_dir(&folder).unwrap();
    (root, folder, id)
}

fn identity(folder: &Path) -> LibraryFile {
    LibraryFile::parse(&fs::read(folder.join(LIBRARY_FILE)).unwrap()).unwrap()
}

#[test]
fn the_mark_goes_when_the_folder_is_back() {
    let (_root, folder, id) = left("left-back");
    write_library_file(&folder, &id, true).unwrap();
    remove_left_mark(&folder).unwrap();
    let file = identity(&folder);
    assert_eq!((file.id, file.importing), (id, false));
}

#[test]
fn a_folder_that_names_another_library_stays_as_it_is() {
    let (_root, folder, _) = left("left-old");
    let new = LibraryId("left-new".into());
    write_library_file(&folder, &new, true).unwrap();
    remove_left_mark(&folder).unwrap();
    let file = identity(&folder);
    assert_eq!((file.id, file.importing), (new, true));
}

#[test]
fn a_library_that_is_deleted_leaves_no_removal() {
    let (_root, folder, id) = left("left-deleted");
    forget_left_mark(&id);
    remove_left_mark(&folder).unwrap();
    assert!(!folder.join(LIBRARY_FILE).exists());
}
