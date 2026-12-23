//! A Mac that copies a `.sdr` folder to a FAT volume writes a `._<name>` file beside each
//! file with an extended attribute (AppleDouble). It has the extension of its file and
//! sorts before it, and it is no KRDS file: the book reads its own files.

use std::fs;
use std::path::Path;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{
    KindleBook, KrdsHighlight, krds_annotations, krds_reading_state, write_kindle,
};

use crate::KindleDevice;

const QUOTE: &str = "Fear is the mind-killer.";

/// The start of an AppleDouble file: the magic number, the version 2, and the filler.
const APPLE_DOUBLE: &[u8] = b"\x00\x05\x16\x07\x00\x02\x00\x00Mac OS X        ";

fn book(path: &str, uid: u32) -> KindleBook {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![QUOTE.into()], vec!["The spice must flow.".into()]];
    KindleBook::new(path, spec, uid)
}

/// Writes `Dune.azw3f` and `Dune.azw3r` into `sdr`, each with its `._` file. The highlight
/// goes from `start` to `end`, and the last-read position is `start`.
fn write_state(sdr: &Path, start: u32, end: u32) {
    fs::create_dir_all(sdr).unwrap();
    let time = 1_791_201_600_000;
    let highlight = KrdsHighlight {
        start,
        end,
        time,
        color: None,
    };
    fs::write(sdr.join("Dune.azw3f"), krds_reading_state(start, time)).unwrap();
    fs::write(sdr.join("Dune.azw3r"), krds_annotations(&[highlight])).unwrap();
    for name in ["._Dune.azw3f", "._Dune.azw3r"] {
        fs::write(sdr.join(name), APPLE_DOUBLE).unwrap();
    }
}

#[test]
fn a_book_reads_its_highlights_and_progress_beside_the_files_of_macos() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let azw3 = book("documents/Dune.azw3", 0xA3A3);
    let start = azw3.position_of(QUOTE, 0);
    let end = start + QUOTE.len() as u32;
    write_kindle(&mount, std::slice::from_ref(&azw3));
    write_state(&mount.join("documents/Dune.sdr"), start, end);

    let state = KindleDevice::at(&mount).unwrap().book_state(&azw3.path);

    let texts: Vec<&str> = state.annotations.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(
        (texts, state.last_read, state.unread_highlights),
        (vec![QUOTE], Some(u64::from(start)), false),
        "the book took a `._` file of macOS as its own file"
    );
}

/// "Remove from device" takes the `._` files of the KRDS files with them.
#[test]
fn a_removed_book_leaves_no_file_of_macos_in_a_shared_folder() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let azw3 = book("documents/Dune.azw3", 0xA3A3);
    let mobi = book("documents/Dune.mobi", 0xD00E);
    write_kindle(&mount, &[azw3.clone(), mobi]);
    let sdr = mount.join("documents/Dune.sdr");
    write_state(&sdr, 0, 4);
    fs::write(sdr.join("Dune.mbs"), krds_reading_state(0, 1)).unwrap();

    let device = KindleDevice::at(&mount).unwrap();
    assert!(device.remove_book(&azw3.path).unwrap());

    let left: Vec<String> = fs::read_dir(&sdr)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(left, ["Dune.mbs"]);
}
