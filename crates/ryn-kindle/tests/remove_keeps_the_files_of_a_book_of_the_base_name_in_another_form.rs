//! "Remove from device" of a book that Readwyn sent (`Café - Anne Martin.mobi`, its name
//! in NFC) keeps the last-read place and the highlights of another book of the same base
//! name that the user copied (`Café - Anne Martin.azw`, its name in NFD), in the `.sdr`
//! folder that the Kindle keeps for that other book (`docs/devices/kindle.md`, "The files beside a
//! book").
//!
//! The `.sdr` folder is named after the base name, so a book file of the same base name
//! with another extension (`.azw`, `.prc`) owns it as much as a book file of the same full
//! name does.

use std::fs;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, write_kindle};
use ryn_kindle::KindleDevice;

/// The book that Readwyn sent: `documents/<title> - <first author>.mobi`, in NFC as the
/// library records it (`docs/devices/kindle.md`, "Sending books").
const SENT: &str = "documents/Caf\u{e9} - Anne Martin.mobi";
/// Its `.sdr` folder in NFC. The Kindle has not opened the sent book yet, so it is not
/// there.
const SENT_SDR: &str = "documents/Caf\u{e9} - Anne Martin.sdr";
/// A MOBI 7 book that the user copied from an archive made on a Mac: the same base name in
/// NFD, with the extension `.azw` (a MOBI 7 book, `docs/devices/kindle.md`).
const COPIED: &str = "documents/Cafe\u{301} - Anne Martin.azw";
/// The `.sdr` folder that the Kindle keeps for the copied book, under its own name (NFD).
const COPIED_SDR: &str = "documents/Cafe\u{301} - Anne Martin.sdr";

fn book(path: &str, uid: u32) -> KindleBook {
    let mut spec = BookSpec::new("Caf\u{e9}", "Anne Martin");
    spec.chapters = vec![vec!["The first paragraph of the book.".into()]];
    KindleBook::new(path, spec, uid)
}

#[test]
fn removing_the_sent_book_keeps_the_sdr_files_of_a_copied_book_of_its_base_name_in_another_form() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(
        &mount,
        &[book(SENT, 0x0000_0A01), book(COPIED, 0x0000_0B02)],
    );

    // The Kindle opened only the copied book: its `.sdr` folder in NFD, with the files of
    // a MOBI 7 book (`.mbs`: the last-read place, `.mbp1`: the highlights and notes).
    let copied_sdr = mount.join(COPIED_SDR);
    fs::create_dir_all(&copied_sdr).unwrap();
    let copied_state = copied_sdr.join("Cafe\u{301} - Anne Martin.mbs");
    let copied_notes = copied_sdr.join("Cafe\u{301} - Anne Martin.mbp1");
    fs::write(&copied_state, b"the last-read place of the copied book").unwrap();
    fs::write(
        &copied_notes,
        b"the highlights and notes of the copied book",
    )
    .unwrap();
    if mount.join(SENT_SDR).exists() {
        // APFS on a Mac finds a name in any Unicode form: there the two base names are one.
        // FAT on Linux, NTFS, and the copy of the device on a server (ext4) keep them
        // apart (`docs/devices/kindle.md`, "Removing a book from the device").
        ryn_test_rules::skip("the file system of the test keeps one name for both Unicode forms");
        return;
    }

    let device = KindleDevice::at(&mount).expect("a Kindle");
    assert!(
        device.remove_book(SENT).unwrap(),
        "the sent book is removed"
    );
    assert!(!mount.join(SENT).exists(), "the file of the sent book goes");
    assert!(
        mount.join(COPIED).exists(),
        "the copied book stays on the Kindle"
    );
    assert!(
        copied_state.exists() && copied_notes.exists(),
        "\"Remove from device\" of `{SENT}` (never opened, no `.sdr` folder of its own) deleted \
         the last-read place and the highlights of the other book `{COPIED}` from its `.sdr` \
         folder `{COPIED_SDR}` (its base name in NFD): `FatFolders::beside` gave the removed \
         book the folder of another book file of its base name in another Unicode form"
    );
}
