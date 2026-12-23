//! The books whose highlights are on the Kindle but do not read ([`Annotations::unread`]):
//! a damaged or too large file is not a book without highlights
//! (`docs/devices/kindle.md`, "A sync that stops").

use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, KrdsHighlight, kindle_mbp, krds_annotations, write_kindle};

const DUNE: &str = "documents/Dune.mobi";
const KFX: &str = "documents/Emma.kfx";

/// A Kindle with a MOBI book and a KFX book, each without a file of highlights.
fn device() -> (tempfile::TempDir, KindleDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let dune = KindleBook::new(DUNE, BookSpec::new("Dune", "Frank Herbert"), 0xABCD);
    write_kindle(&mount, &[dune]);
    fs::write(mount.join(KFX), b"a KFX container").unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    (root, device)
}

/// Writes the file at `path` of the device, with its folder.
fn write(device: &KindleDevice, path: &str, bytes: &[u8]) {
    let file = device.mount.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, bytes).unwrap();
}

/// Makes the file at `path` of the device `length` bytes long.
fn set_length(device: &KindleDevice, path: &str, length: u64) {
    let file = fs::OpenOptions::new()
        .write(true)
        .open(device.mount.join(path))
        .unwrap();
    file.set_len(length).unwrap();
}

fn unread(device: &KindleDevice) -> Vec<String> {
    let mut paths: Vec<String> = device
        .read_annotations_checked()
        .unwrap()
        .unread
        .into_iter()
        .collect();
    paths.sort();
    paths
}

#[test]
fn a_krds_file_that_does_not_parse_or_is_too_large_is_unread() {
    let (_root, device) = device();
    let file = "documents/Dune.sdr/Dune.mbp1";
    fs::create_dir_all(device.mount.join("documents/Dune.sdr")).unwrap();
    assert_eq!(unread(&device), [""; 0], "a book without the file");
    let data = krds_annotations(&[KrdsHighlight {
        start: 10,
        end: 20,
        time: 1_791_201_600_000,
        color: None,
    }]);
    write(&device, file, &data);
    assert_eq!(unread(&device), [""; 0]);
    write(&device, file, &data[..data.len() - 1]);
    assert_eq!(unread(&device), [DUNE]);
    write(&device, file, b"");
    assert_eq!(unread(&device), [DUNE]);
    write(&device, file, &data);
    set_length(&device, file, MAX_STATE_FILE + 1);
    assert_eq!(unread(&device), [DUNE]);
}

#[test]
fn an_mbp_file_that_ends_early_or_is_no_mbp_file_or_is_too_large_is_unread() {
    let (_root, device) = device();
    let file = "documents/Dune.mbp";
    let data = kindle_mbp("Dune", 0xABCD, 40, 1_790_000_000, &[]);
    write(&device, file, &data);
    assert_eq!(unread(&device), [""; 0]);
    write(&device, file, &data[..data.len() - 1]);
    assert_eq!(unread(&device), [DUNE]);
    assert_eq!(
        device.book_state(DUNE).last_read,
        Some(40),
        "the last-read position is before the damage"
    );
    write(&device, file, b"not an mbp file");
    assert_eq!(unread(&device), [DUNE]);
    write(&device, file, &data);
    set_length(&device, file, MAX_STATE_FILE + 1);
    assert_eq!(unread(&device), [DUNE]);
}

/// A KFX book takes its highlights from `My Clippings.txt`, not from its KRDS file.
#[test]
fn a_kfx_book_is_unread_if_the_clippings_are_too_large_and_not_for_its_krds_file() {
    let (_root, device) = device();
    write(&device, "documents/Emma.sdr/Emma.yjr", b"damaged");
    write(&device, clippings::CLIPPINGS, b"");
    assert_eq!(unread(&device), [""; 0]);
    set_length(&device, clippings::CLIPPINGS, MAX_CLIPPINGS_FILE + 1);
    assert_eq!(unread(&device), [KFX]);
}
