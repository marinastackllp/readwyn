//! A folder of a device that does not read is a fault of the device, never a folder
//! without the name (`docs/storage.md`, "Faults of the computer"). A write, a removal, and
//! a checked read stop with the fault; only the lenient lookups take the folder as empty.
//! The fault is a folder of `test_faults`: root reads a folder without permission.

use super::*;

/// A book of the device in another letter case. A file system that compares names byte for
/// byte (ext4) finds it only in the names of its folder. A file system that folds the
/// letter case (APFS, NTFS) finds it at its joined path, and so needs no read of the folder.
const OTHER_CASE: &str = "documents/Dune.mobi";

/// A book that is not on the device. Only the names of its folder tell it, on every file
/// system.
const NOT_THERE: &str = "documents/Emma.mobi";

/// A device with the book `documents/dune.mobi` and the folder `documents`.
fn device() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let documents = root.path().join("documents");
    fs::create_dir_all(&documents).unwrap();
    fs::write(documents.join("dune.mobi"), b"book").unwrap();
    fs::write(documents.join("dune.mbp"), b"state").unwrap();
    (root, documents)
}

fn is_fault(error: &DeviceError) -> bool {
    error.fault().is_some()
}

/// The joined path of [`OTHER_CASE`] if the file system of the device finds the book there
/// (it folds the letter case), else `None`. Read it before the fault.
fn found_at_joined_path(root: &Path) -> Option<PathBuf> {
    let joined = root.join(OTHER_CASE);
    joined.is_file().then_some(joined)
}

/// Checks a lookup of [`OTHER_CASE`] in the folder that does not read: the fault, or the
/// book at its joined path on a file system that folds the letter case. Never a miss.
fn assert_fault_or_joined(result: Result<Option<PathBuf>, DeviceError>, joined: &Option<PathBuf>) {
    match joined {
        Some(joined) => assert_eq!(result.unwrap(), Some(joined.clone())),
        None => assert!(is_fault(&result.unwrap_err())),
    }
}

#[test]
fn a_write_or_a_removal_stops_when_the_folder_does_not_read() {
    let (root, documents) = device();
    let joined = found_at_joined_path(root.path());
    let _fault = test_faults::fail_reads_of(&documents);
    let error = found_device_file(root.path(), NOT_THERE).unwrap_err();
    assert!(is_fault(&error), "{error}");
    let error = FileFinder::new().found(root.path(), NOT_THERE).unwrap_err();
    assert!(is_fault(&error), "{error}");
    assert_fault_or_joined(
        found_device_file(root.path(), OTHER_CASE).map(Some),
        &joined,
    );
    assert_fault_or_joined(
        FileFinder::new().found(root.path(), OTHER_CASE).map(Some),
        &joined,
    );
}

#[test]
fn a_checked_lookup_stops_when_the_folder_does_not_read() {
    let (root, documents) = device();
    let joined = found_at_joined_path(root.path());
    let mut finder = FileFinder::new();
    assert_eq!(
        finder.stored_checked(root.path(), OTHER_CASE).unwrap(),
        Some(documents.join("dune.mobi"))
    );
    let _fault = test_faults::fail_reads_of(&documents);
    for path in [OTHER_CASE, NOT_THERE] {
        // The names that the volume stores come only from the folder, on every file system.
        let mut finder = FileFinder::new();
        assert!(is_fault(
            &finder.stored_checked(root.path(), path).unwrap_err()
        ));
        assert!(is_fault(
            &stored_path_checked(root.path(), path).unwrap_err()
        ));
    }
    let mut finder = FileFinder::new();
    assert!(is_fault(
        &finder.find_checked(root.path(), NOT_THERE).unwrap_err()
    ));
    assert_fault_or_joined(finder.find_checked(root.path(), OTHER_CASE), &joined);
    // The lenient lookups take the folder as one without the file, as before.
    for path in [OTHER_CASE, NOT_THERE] {
        assert_eq!(finder.stored(root.path(), path), None);
    }
    assert_eq!(finder.find(root.path(), NOT_THERE), None);
    assert_eq!(find_file(root.path(), NOT_THERE), None);
    assert_eq!(finder.find(root.path(), OTHER_CASE), joined);
    assert_eq!(find_file(root.path(), OTHER_CASE), joined);
}

#[test]
fn the_files_beside_a_book_stop_when_the_folder_does_not_read() {
    let (_root, documents) = device();
    let book = documents.join("dune.mobi");
    let is_book = |name: &str| name.ends_with(".mobi");
    let mbp = |book: &Path| book.with_extension("mbp");
    let folders = FatFolders::default();
    assert_eq!(
        folders
            .all_beside_checked(&book, &is_book, &mbp)
            .unwrap()
            .len(),
        1
    );
    let _fault = test_faults::fail_reads_of(&documents);
    let folders = FatFolders::default();
    assert!(is_fault(
        &folders
            .all_beside_checked(&book, &is_book, &mbp)
            .unwrap_err()
    ));
    assert!(is_fault(
        &folders.beside_checked(&book, &is_book, &mbp).unwrap_err()
    ));
    // The lenient form finds nothing, as before.
    assert!(folders.all_beside(&book, &is_book, &mbp).is_empty());
}

#[test]
fn a_folder_that_is_not_there_is_no_fault() {
    let (root, _documents) = device();
    let mut finder = FileFinder::new();
    assert_eq!(
        finder
            .stored_checked(root.path(), "missing/Dune.mobi")
            .unwrap(),
        None
    );
    assert_eq!(
        finder
            .find_checked(root.path(), "documents/dune.mobi/inside")
            .unwrap(),
        None
    );
    assert_eq!(
        found_device_file(root.path(), "missing/Dune.mobi").unwrap(),
        root.path().join("missing/Dune.mobi")
    );
}
