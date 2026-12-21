//! A folder or a book file of the Kindle that does not read stops a removal, a send, and a
//! checked read with the fault: it is never a folder without the files of the book
//! (`docs/devices/kindle.md`, "A sync that stops"; `docs/storage.md`, "Faults of the computer").
//! A folder fault comes from `ryn_device::files::test_faults`: the tests run as root, and
//! root reads a folder without permission.

use super::*;
use ryn_device::files::test_faults;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};

/// A classic Kindle with Dune and its `.mbp`, opened at its middle.
fn device() -> (tempfile::TempDir, KindleDevice, KindleBook) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KindleBook::new(
        "documents/Dune.mobi",
        BookSpec::new("Dune", "Frank Herbert"),
        0x0000_ABCD,
    );
    let length = book.html().len() as u32;
    book.mbp = Some(kindle_mbp("Dune", book.uid, length / 2, 1_790_000_000, &[]));
    write_kindle(&root.path().join("Kindle"), std::slice::from_ref(&book));
    let device = detect(root.path()).remove(0);
    (root, device, book)
}

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_removal_stops_when_the_folder_of_the_book_does_not_read() {
    let (_root, device, book) = device();
    let documents = device.mount.join("documents");
    let before = names_in(&documents);
    assert!(before.contains(&"Dune.mbp".to_owned()), "{before:?}");
    {
        let _fault = test_faults::fail_reads_of(&documents);
        let error = device.remove_book(&book.path).unwrap_err();
        assert!(error.fault().is_some(), "{error}");
    }
    assert_eq!(names_in(&documents), before);
    // A book whose name is in another letter case on the device is found only in the
    // names of its folder: the fault is no book that is gone.
    fs::rename(documents.join("Dune.mobi"), documents.join("dune.mobi")).unwrap();
    let before = names_in(&documents);
    {
        let _fault = test_faults::fail_reads_of(&documents);
        let error = device.remove_book(&book.path).unwrap_err();
        assert!(error.fault().is_some(), "{error}");
    }
    assert_eq!(names_in(&documents), before);
    assert!(device.remove_book(&book.path).unwrap());
}

#[test]
fn a_reading_state_stops_when_the_folder_of_the_book_does_not_read() {
    let (_root, device, book) = device();
    let documents = device.mount.join("documents");
    assert!(
        device
            .book_state_checked(&book.path)
            .unwrap()
            .last_read
            .is_some()
    );
    let _fault = test_faults::fail_reads_of(&documents);
    let error = device.book_state_checked(&book.path).unwrap_err();
    assert!(error.fault().is_some(), "{error}");
    assert!(device.read_annotations_checked().is_err());
}

#[test]
fn a_send_stops_when_the_folder_of_the_book_does_not_read() {
    let (_root, device, book) = device();
    let documents = device.mount.join("documents");
    fs::rename(documents.join("Dune.mobi"), documents.join("dune.mobi")).unwrap();
    // A volume that ignores case (APFS, FAT) finds the stored file under the name of the
    // book itself: the send reads no folder and writes that file.
    let ignores_case = documents.join("Dune.mobi").exists();
    let before = names_in(&documents);
    {
        let _fault = test_faults::fail_reads_of(&documents);
        let result = device.write_book(b"new book", &book.path);
        if !ignores_case {
            let error = result.unwrap_err();
            assert!(error.fault().is_some(), "{error}");
        }
    }
    // No second copy of the book beside the stored file.
    assert_eq!(names_in(&documents), before);
}

/// A book file beside the book whose read fails: its format is not known, so the KRDS files
/// of the shared `.sdr` folder can be its files. The removal stops before it deletes a
/// file. The memory file of this process opens, and its read fails with a disk error.
#[cfg(target_os = "linux")]
#[test]
fn a_removal_stops_when_another_book_of_the_folder_does_not_read() {
    let (_root, device, book) = device();
    let documents = device.mount.join("documents");
    let memory = PathBuf::from(format!("/proc/{}/mem", std::process::id()));
    std::os::unix::fs::symlink(&memory, documents.join("Dune.azw")).unwrap();
    let sdr = documents.join("Dune.sdr");
    fs::create_dir(&sdr).unwrap();
    fs::write(sdr.join("Dune.mbs"), b"page turns").unwrap();
    fs::write(sdr.join("Dune.mbp1"), b"annotations").unwrap();
    let before = names_in(&documents);
    let error = device.remove_book(&book.path).unwrap_err();
    assert!(error.fault().is_some(), "{error}");
    assert_eq!(names_in(&documents), before);
    assert_eq!(names_in(&sdr), ["Dune.mbp1", "Dune.mbs"]);
}
