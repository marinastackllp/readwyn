use super::*;
use ryn_device::files::test_faults;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, KrdsHighlight, krds_annotations, write_kindle};

const DUNE: &str = "documents/Dune.mobi";

fn kindle() -> (tempfile::TempDir, KindleDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let dune = KindleBook::new(DUNE, BookSpec::new("Dune", "Frank Herbert"), 0xABCD);
    write_kindle(&mount, &[dune]);
    let sdr = mount.join("documents/Dune.sdr");
    fs::create_dir_all(&sdr).unwrap();
    let highlight = KrdsHighlight {
        start: 10,
        end: 20,
        time: 1_791_201_600_000,
        color: None,
    };
    fs::write(sdr.join("Dune.mbp1"), krds_annotations(&[highlight])).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    (root, device)
}

#[test]
fn a_kindle_with_a_folder_whose_listing_fails_is_found_with_the_books_before_the_error() {
    let (root, device) = kindle();
    let _fault = test_faults::fail_after_entries_of(&device.mount.join(DOCUMENTS));
    let found = detect(root.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].book_count(), 1);
}

#[test]
fn a_sync_stops_at_a_folder_whose_listing_fails() {
    let (_root, device) = kindle();
    assert_eq!(device.read_annotations_checked().unwrap().found.len(), 1);
    for folder in [DOCUMENTS, "documents/Dune.sdr"] {
        let _fault = test_faults::fail_after_entries_of(&device.mount.join(folder));
        assert!(device.read_annotations_checked().is_err(), "{folder}");
    }
}
