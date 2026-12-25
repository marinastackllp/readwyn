use super::*;
use ryn_device::files::test_faults;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};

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
    // On Windows, a file that replaces another file brings the letter case of its own name.
    let compared = |names: Vec<String>| match cfg!(windows) {
        true => names.iter().map(|name| name.to_lowercase()).collect(),
        false => names,
    };
    assert_eq!(compared(names_in(&documents)), compared(before));
}

/// The memory file of this process opens, and its read fails with a disk error.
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
