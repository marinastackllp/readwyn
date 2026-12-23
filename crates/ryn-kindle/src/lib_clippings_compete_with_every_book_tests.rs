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

    let mut spec = BookSpec::new("Dune Messiah", "Frank Herbert");
    spec.chapters = vec![vec!["The Emperor stood at the window.".into()]];
    write_kindle(&mount, &[KindleBook::new(MESSIAH, spec, 0x0000_1234)]);
    fs::write(
        mount.join("system/version.txt"),
        b"Kindle 5.16.2.1.1 (4001)\n",
    )
    .unwrap();
    fs::write(mount.join(KFX), b"a KFX container that is not a MOBI book").unwrap();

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

/// `My Clippings.txt` keeps the clippings of a book that is no longer on the Kindle. The
/// name of a KFX file can lack the series or the subtitle of its title.
#[test]
fn a_clipping_of_a_removed_book_does_not_go_to_a_book_of_a_shorter_title() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[]);
    fs::write(mount.join(KFX), b"a KFX container that is not a MOBI book").unwrap();
    let clippings: String = [
        ("Dune (Dune Chronicles, Book 1) (Frank Herbert)", "series"),
        ("Dune: Deluxe Edition (Frank Herbert)", "subtitle"),
        ("Dune? A Guide (Frank Herbert)", "question"),
        ("Dune (Frank Herbert)", "title"),
        ("Dune Messiah (Frank Herbert)", "sequel"),
        ("Dune's Children (Frank Herbert)", "inside a word"),
        ("Dune: House Atreides (Brian Herbert;Kevin J. Anderson)", "other author"),
    ]
    .iter()
    .zip(1..)
    .map(|((title, text), at)| {
        format!(
            "{title}\r\n- Your Highlight on page {at} | Location {at}0-{at}1 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\r\n{text}\r\n==========\r\n"
        )
    })
    .collect();
    fs::write(mount.join("documents/My Clippings.txt"), clippings).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    let texts: Vec<String> = device
        .read_annotations()
        .into_iter()
        .map(|a| a.text)
        .collect();
    assert_eq!(texts, ["series", "subtitle", "question", "title"]);
}
