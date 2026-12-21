//! The owner of each file beside a book for each kind of book (`docs/devices/kindle.md`, "The files
//! beside a book"): every book extension against every extension of a file beside a book,
//! for a lone book and beside a second book of the base name of every other extension. A
//! Kindle keeps some of these files for one kind of book only (`kinds_of`): a book of
//! another kind neither reads nor removes
//! such a file.

use std::fs;
use std::path::Path;

use super::{KindleDevice, sidecar};

/// The book extensions: MOBI 7, KF8, KFX, Topaz, PDF, and text.
const BOOKS: [&str; 11] = [
    "mobi", "azw", "azw3", "kfx", "azw8", "yj", "prc", "azw1", "tpz", "pdf", "txt",
];

/// The extensions of the files beside a book and the book extensions of their kind, from
/// the documents of the device. `None`: the documents give no kind, so every book file.
const OWNERS: [(&str, Option<&[&str]>); 10] = [
    ("mbp", Some(&["mobi", "azw", "prc", "txt"])),
    ("mbs", Some(&["mobi", "azw", "prc"])),
    ("mbp1", Some(&["mobi", "azw", "prc"])),
    // KF8; a KF8 book can have the extension of a MOBI book.
    ("han", Some(&["azw3", "mobi", "azw", "prc"])),
    ("pdr", Some(&["pdf"])),
    ("tan", Some(&["azw1", "tpz"])),
    ("sdr", None),
    ("ea", None),
    ("apnx", None),
    ("phl", None),
];

fn of_the_kind(book: &str, kinds: Option<&[&str]>) -> bool {
    kinds.is_none_or(|kinds| kinds.contains(&book))
}

/// A classic Kindle in `root` with `Dune.<extension>` for each of `books`, and the file
/// beside a book `name` (a folder for `.sdr`). The path of the file beside a book.
fn kindle(root: &Path, books: &[&str], name: &str) -> (KindleDevice, std::path::PathBuf) {
    let mount = root.join("Kindle");
    let documents = mount.join("documents");
    fs::create_dir_all(&documents).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), b"Kindle 4.1.0\n").unwrap();
    for book in books {
        fs::write(documents.join(format!("Dune.{book}")), b"a book").unwrap();
    }
    let side = documents.join(name);
    if name.ends_with(".sdr") {
        fs::create_dir(&side).unwrap();
    } else {
        fs::write(&side, b"the reading state").unwrap();
    }
    (KindleDevice::at(&mount).expect("a Kindle"), side)
}

#[test]
fn each_kind_of_book_reads_and_removes_only_the_files_beside_a_book_of_its_kind() {
    let mut checked = 0;
    for (extension, kinds) in OWNERS {
        for book in BOOKS {
            let owns = of_the_kind(book, kinds);
            // A lone book: the short form and the full form of its name.
            for name in [
                format!("Dune.{extension}"),
                format!("Dune.{book}.{extension}"),
            ] {
                let case = format!("Dune.{book} alone, {name}");
                let root = tempfile::tempdir().unwrap();
                let (device, side) = kindle(root.path(), &[book], &name);
                let file = device.mount.join(format!("documents/Dune.{book}"));
                assert_eq!(
                    sidecar(&file, extension),
                    owns.then(|| side.clone()),
                    "{case}: the read"
                );
                device
                    .remove_book(&format!("documents/Dune.{book}"))
                    .unwrap();
                assert_eq!(!side.exists(), owns, "{case}: the removal");
                checked += 1;
            }
            // Beside a second book of the base name.
            for other in BOOKS.iter().filter(|other| **other != book) {
                let name = format!("Dune.{extension}");
                let case = format!("Dune.{book} beside Dune.{other}, {name}");
                let root = tempfile::tempdir().unwrap();
                let (device, side) = kindle(root.path(), &[book, other], &name);
                let file = device.mount.join(format!("documents/Dune.{book}"));
                assert_eq!(
                    sidecar(&file, extension),
                    owns.then(|| side.clone()),
                    "{case}: the read"
                );
                // The book owns the file alone only if the other book is of another kind.
                let alone = owns && !of_the_kind(other, kinds);
                device
                    .remove_book(&format!("documents/Dune.{book}"))
                    .unwrap();
                assert_eq!(!side.exists(), alone, "{case}: the removal");
                checked += 1;
            }
        }
    }
    eprintln!("{checked} combinations checked");
}
