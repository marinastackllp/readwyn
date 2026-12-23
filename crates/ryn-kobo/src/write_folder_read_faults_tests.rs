use super::*;
use ryn_device::files::test_faults;
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};

const DUNE: &str = "Books/Herbert - Dune.kepub.epub";

fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut dune = KoboBook::new(DUNE, "Dune", "Herbert");
    dune.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
    dune.highlights = vec![KoboHighlight::new(
        "kobo-1",
        "OEBPS/ch1.xhtml",
        "Spice.",
        None,
    )];
    write_device(&root.path().join("KOBOeReader"), &[dune]);
    let device = crate::detect(root.path()).remove(0);
    fs::create_dir(device.mount.join("New")).unwrap();
    fs::write(device.mount.join("New/Emma.epub"), b"new").unwrap();
    (root, device)
}

#[test]
fn nothing_is_written_while_a_folder_that_can_hold_a_new_book_does_not_read() {
    let (root, device) = device();
    let before = fs::read(device.database()).unwrap();
    let write = DeviceWrite {
        deletes: vec!["kobo-1".into()],
        ..DeviceWrite::default()
    };
    let _fault = test_faults::fail_reads_of(&device.mount.join("New"));
    let error = device
        .write_annotations(&write, &root.path().join("backups"), Timestamp(1))
        .unwrap_err();
    assert!(error.fault().is_some(), "{error}");
    assert_eq!(fs::read(device.database()).unwrap(), before);
    assert_eq!(device.read_annotations().unwrap().len(), 1);
    assert_eq!(device.list_books().unwrap().len(), 1);
}

#[test]
fn a_removal_stops_while_a_folder_that_can_hold_a_new_book_does_not_read() {
    let (_root, device) = device();
    let _fault = test_faults::fail_reads_of(&device.mount.join("New"));
    let error = device.remove_book(DUNE).unwrap_err();
    assert!(error.fault().is_some(), "{error}");
    assert!(device.mount.join(DUNE).is_file());
}

#[test]
fn the_folder_of_windows_that_nobody_may_read_stops_no_write() {
    let (_root, device) = device();
    fs::remove_file(device.mount.join("New/Emma.epub")).unwrap();
    let of_windows = device.mount.join("System Volume Information");
    fs::create_dir(&of_windows).unwrap();
    let _fault = test_faults::fail_reads_of(&of_windows);
    assert_eq!(device.books_being_added().unwrap(), [""; 0]);
}
