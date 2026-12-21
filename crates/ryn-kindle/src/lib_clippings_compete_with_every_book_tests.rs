//! A clipping goes to the book of the longest title that it names, among every book of
//! the Kindle: a readable MOBI book with a longer title wins over a KFX book.

use std::fs;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, write_kindle};

use super::KindleDevice;

const KFX: &str = "documents/Dune_B00B7NPRY8.kfx";
const MESSIAH: &str = "documents/Dune Messiah - Frank Herbert.mobi";

#[test]
fn a_clipping_of_a_mobi_book_does_not_go_to_a_kfx_book_of_a_shorter_title() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");

    // A Kindle of firmware 5 with "Dune Messiah" as a MOBI book (Readwyn reads its
    // highlights from its own files) and "Dune" as a KFX book (Readwyn reads its
    // highlights from `My Clippings.txt`).
    let mut spec = BookSpec::new("Dune Messiah", "Frank Herbert");
    spec.chapters = vec![vec!["The Emperor stood at the window.".into()]];
    write_kindle(&mount, &[KindleBook::new(MESSIAH, spec, 0x0000_1234)]);
    fs::write(
        mount.join("system/version.txt"),
        b"Kindle 5.16.2.1.1 (4001)\n",
    )
    .unwrap();
    fs::write(mount.join(KFX), b"a KFX container that is not a MOBI book").unwrap();

    // The Kindle adds a highlight in Dune Messiah to `My Clippings.txt`, under the title
    // that the Kindle shows for the book.
    let clippings = "\u{feff}Dune Messiah (Frank Herbert)\r\n\
        - Your Highlight on page 3 | Location 40-41 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\
        \r\n\
        The Emperor stood at the window.\r\n\
        ==========\r\n";
    fs::write(mount.join("documents/My Clippings.txt"), clippings).unwrap();

    let device = KindleDevice::at(&mount).unwrap();
    let on_dune: Vec<String> = device
        .read_annotations()
        .into_iter()
        .filter(|a| a.book_path == KFX)
        .map(|a| a.text)
        .collect();
    assert!(
        on_dune.is_empty(),
        "the highlight of \"Dune Messiah\" was given to the KFX book \"Dune\": {on_dune:?}"
    );
}
