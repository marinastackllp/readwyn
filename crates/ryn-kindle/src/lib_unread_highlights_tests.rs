use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, KrdsHighlight, kindle_mbp, krds_annotations, write_kindle};

const DUNE: &str = "documents/Dune.mobi";
const KFX: &str = "documents/Emma.kfx";

fn device() -> (tempfile::TempDir, KindleDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let dune = KindleBook::new(DUNE, BookSpec::new("Dune", "Frank Herbert"), 0xABCD);
    write_kindle(&mount, &[dune]);
    fs::write(mount.join(KFX), b"a KFX container").unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    (root, device)
}

fn write(device: &KindleDevice, path: &str, bytes: &[u8]) {
    let file = device.mount.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, bytes).unwrap();
}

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

#[test]
fn a_kfx_book_is_unread_if_the_clippings_are_too_large_and_not_for_its_krds_file() {
    let (_root, device) = device();
    write(&device, "documents/Emma.sdr/Emma.yjr", b"damaged");
    write(&device, clippings::CLIPPINGS, b"");
    assert_eq!(unread(&device), [""; 0]);
    set_length(&device, clippings::CLIPPINGS, MAX_CLIPPINGS_FILE + 1);
    assert_eq!(unread(&device), [KFX]);
}

/// The name of a KFX file can lack a part of the title, and calibre can spell the author in
/// another way: such a clipping can be of the book, so a sync must not take it as deleted.
#[test]
fn a_kfx_book_is_unsure_if_a_clipping_that_can_be_of_it_does_not_go_to_it() {
    let clipping = |title: &str| {
        format!(
            "{title}\r\n- Your Highlight on page 1 | Location 10-11 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\r\nA highlight.\r\n==========\r\n"
        )
    };
    let (_root, device) = device();
    for (titles, expected) in [
        (vec!["Emma (Jane Austen)"], vec![]),
        (vec!["Persuasion (Jane Austen)"], vec![]),
        (vec!["Emma Annotated (Jane Austen)"], vec![KFX]),
        (
            vec!["Emma (Jane Austen)", "Emma: A Life (Ann Other)"],
            vec![KFX],
        ),
    ] {
        let text: String = titles.iter().map(|title| clipping(title)).collect();
        write(&device, clippings::CLIPPINGS, text.as_bytes());
        let read = device.read_annotations_checked().unwrap();
        let unsure: Vec<String> = read.unsure.into_iter().collect();
        assert_eq!(unsure, expected, "{titles:?}");
        assert_eq!(read.unread.len(), 0, "{titles:?}");
    }
}
