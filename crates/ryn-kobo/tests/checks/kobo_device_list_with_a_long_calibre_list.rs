//! The list of the books of a Kobo looks up the calibre entry of each book file in a map:
//! many new book files and a long `metadata.calibre` do not stall the e-reader screen
//! (`docs/security.md`, "A lookup in a list of the data uses a map or an index").

use std::fmt::Write as _;
use std::fs;
use std::time::Duration;

use ryn_fixtures::kobo::write_device;
use ryn_kobo::detect;

/// The book files that the device database has no row for (copied after the last eject).
const FILES: usize = 30_000;

/// The entries of `metadata.calibre` (about 21 MB): under `MAX_CALIBRE_ENTRIES` (500,000),
/// so the last entry is read, and under `MAX_CALIBRE_LIST` (128 MiB).
const ENTRIES: usize = 450_000;

#[test]
fn many_new_book_files_and_a_long_calibre_list_list_in_time() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[]);
    let books = mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    for i in 0..FILES {
        fs::write(books.join(format!("f{i:07}.epub")), b"x").unwrap();
    }
    let mut calibre = String::from("[");
    for i in 0..ENTRIES {
        if i > 0 {
            calibre.push(',');
        }
        write!(calibre, r#"{{"lpath":"Books/c{i:07}.epub","title":"T"}}"#).unwrap();
    }
    // The last entry names a file of the device: its title comes from the list.
    write!(
        calibre,
        r#",{{"lpath":"Books/f0000007.epub","title":"Seven"}}"#
    )
    .unwrap();
    calibre.push(']');
    assert!(calibre.len() < 128 << 20, "under MAX_CALIBRE_LIST");
    fs::write(mount.join("metadata.calibre"), calibre).unwrap();
    let device = detect(root.path()).remove(0);

    let books = ryn_test_rules::cpu::within(
        Duration::from_secs(30),
        &format!(
            "the list of a Kobo with {FILES} book files that it has not imported and a \
             `metadata.calibre` of {ENTRIES} entries"
        ),
        move || device.list_books(),
    )
    .unwrap_or_else(|error| panic!("the list failed: {error}"));
    assert_eq!(books.len(), FILES, "each file is a book");
    let seven = books.iter().find(|b| b.path == "Books/f0000007.epub");
    assert_eq!(seven.map(|b| b.title.as_str()), Some("Seven"));
}
