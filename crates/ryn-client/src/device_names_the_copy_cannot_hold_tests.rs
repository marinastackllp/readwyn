//! A file of the device whose name the copy cannot hold: the copy leaves it out, names it,
//! and keeps the rule that the Kobo is still adding books (`docs/engine/server.md`, "A Kobo or a
//! Kindle on a Mac that is connected to another server").

use super::*;
use ryn_fixtures::kobo::{KoboBook, write_device};

/// The largest name of the copies of these tests. A test folder cannot hold a name over 255
/// bytes, so a name over this limit stands for a long name of a FAT volume.
const LIMIT: usize = 64;

/// A book file under a CJK name of 84 bytes.
const LONG: &str = "Books/吾輩は猫である吾輩は猫である吾輩は猫である吾輩は猫である.kepub.epub";

/// A Kobo in `base` with Dune and the book file at [`LONG`]. The Kobo has added the long
/// book (its row is in the database) if `added`.
fn kobo(base: &Path, added: bool) -> PathBuf {
    let mount = base.join("KOBOeReader");
    let mut books = vec![KoboBook::new(
        "Books/Dune.kepub.epub",
        "Dune",
        "Frank Herbert",
    )];
    if added {
        books.push(KoboBook::new(LONG, "吾輩は猫である", "夏目漱石"));
    }
    write_device(&mount, &books);
    fs::write(mount.join(LONG), b"a book").unwrap();
    mount
}

fn copy_of(base: &Path, mount: &Path) -> DeviceCopy {
    DeviceCopy::make_limited(
        mount,
        &base.join("copies"),
        &base.join("backups"),
        BookFiles::Placeholders,
        LIMIT,
    )
    .unwrap()
}

/// True if the Kobo at `mount` is still adding books, as the server reads it.
fn adding(mount: &Path) -> bool {
    ryn_kobo::KoboDevice {
        mount: mount.to_owned(),
        name: String::new(),
        card: None,
    }
    .adding_books()
    .unwrap()
}

#[test]
fn a_book_file_that_the_kobo_has_not_added_keeps_the_kobo_adding_in_the_copy() {
    let base = tempfile::tempdir().unwrap();
    let mount = kobo(base.path(), false);
    assert!(adding(&mount), "control: the Kobo is still adding the book");

    let copy = copy_of(base.path(), &mount);
    assert!(!copy.root().join(LONG).exists());
    assert!(copy.root().join("Books/Dune.kepub.epub").is_file());
    assert_eq!(
        copy.left_out_books()
            .into_iter()
            .map(|(key, _)| key)
            .collect::<Vec<_>>(),
        [LONG]
    );
    assert!(copy.leaves_out_key(LONG));
    assert!(!copy.leaves_out_key("Books/Dune.kepub.epub"));
    assert!(
        adding(copy.root()),
        "the server must see that the Kobo is still adding books, and write nothing to its \
         database, as the sync on the Mac of the Kobo does"
    );

    // The stand-in is a book file of the same kind, and the write-back takes no change of
    // it, nor of the long name.
    let stand_ins: Vec<&String> = copy.left.stand_ins.keys().collect();
    assert_eq!(stand_ins.len(), 1, "{stand_ins:?}");
    let stand_in = stand_ins[0];
    assert!(stand_in.starts_with("Books/") && stand_in.ends_with(".kepub.epub"));
    assert!(stand_in.rsplit('/').next().unwrap().len() <= LIMIT);
    assert!(copy.root().join(stand_in).is_file());
    for write in [true, false] {
        assert!(!copy.accepts(stand_in, write), "{stand_in} {write}");
    }
    assert!(!copy.accepts(LONG, true));
}

#[test]
fn a_book_file_that_the_kobo_has_added_gets_no_stand_in() {
    let base = tempfile::tempdir().unwrap();
    let mount = kobo(base.path(), true);
    assert!(!adding(&mount), "control");

    let copy = copy_of(base.path(), &mount);
    assert!(copy.left.stand_ins.is_empty(), "{:?}", copy.left.stand_ins);
    assert!(!adding(copy.root()));
    assert_eq!(
        copy.left_out_books(),
        [(LONG.to_owned(), "吾輩は猫である".to_owned())],
        "the copy names the book by the title of its row"
    );
}

#[test]
fn two_long_names_that_share_their_start_get_two_stand_ins() {
    let first = format!("{}1.kepub.epub", "猫".repeat(30));
    let second = format!("{}2.kepub.epub", "猫".repeat(30));
    let (a, b) = (
        stand_in_name(&first, true, LIMIT),
        stand_in_name(&second, true, LIMIT),
    );
    assert_ne!(a, b);
    for name in [&a, &b] {
        assert!(
            name.len() <= LIMIT && name.ends_with(".kepub.epub"),
            "{name}"
        );
    }
    assert!(stand_in_name(&"猫".repeat(40), false, LIMIT).len() <= LIMIT);
}

#[test]
fn a_kindle_book_of_a_long_name_stays_out_of_the_copy_and_of_the_upload() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Kindle");
    ryn_fixtures::kindle::write_kindle(&mount, &[]);
    let long = format!("documents/{}.pdf", "吾輩は猫である".repeat(4));
    fs::write(mount.join(&long), b"%PDF-1.4").unwrap();
    fs::write(mount.join("documents/Dune.pdf"), b"%PDF-1.4").unwrap();

    let copy = copy_of(base.path(), &mount);
    let keys: Vec<String> = copy
        .left_out_books()
        .into_iter()
        .map(|(key, _)| key)
        .collect();
    assert_eq!(keys, [long]);
    assert_eq!(copy.empty_files(), ["documents/Dune.pdf"]);
    assert!(copy.left.stand_ins.is_empty());
}

/// A name of `count` letters `é` and `extension`, in NFC and in NFD. Each `é` is 2 bytes in
/// NFC and 3 bytes in NFD, the form in which macOS writes a name to a FAT volume.
fn accented(count: usize, extension: &str) -> (String, String) {
    (
        format!("{}{extension}", "\u{e9}".repeat(count)),
        format!("{}{extension}", "e\u{301}".repeat(count)),
    )
}

/// The write-back takes no change of a file that the copy leaves out, or of a stand-in,
/// under any name that the FAT volume finds for it (in another Unicode form or letter
/// case), and no change below a folder that the copy leaves out or holds under a stand-in
/// name. The server names the changed files: a path in NFC of a long name in NFD has fewer
/// bytes, and on a Mac the FAT volume finds the long file under it; a new file under a
/// stand-in folder would add a folder to the device.
#[test]
fn the_write_back_refuses_a_left_out_file_and_a_stand_in_under_every_name_of_fat() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    write_device(
        &mount,
        &[KoboBook::new(
            "Books/Dune.kepub.epub",
            "Dune",
            "Frank Herbert",
        )],
    );
    // A book file whose name the copy holds only in NFC: 45 bytes, 65 bytes in NFD.
    let (composed, decomposed) = accented(20, ".epub");
    fs::create_dir_all(mount.join("Books")).unwrap();
    fs::write(mount.join("Books").join(&decomposed), b"a book").unwrap();
    // A book file in a folder whose name the copy holds only in NFC: 60 bytes, 90 bytes
    // in NFD.
    let (composed_folder, decomposed_folder) = accented(30, "");
    fs::create_dir_all(mount.join(&decomposed_folder)).unwrap();
    fs::write(mount.join(&decomposed_folder).join("Notes.epub"), b"notes").unwrap();
    // A book file in a folder whose name the copy cannot hold in any form.
    let long_folder = "猫".repeat(30);
    fs::create_dir_all(mount.join(&long_folder)).unwrap();
    fs::write(mount.join(&long_folder).join("Cat.epub"), b"a cat").unwrap();

    let copy = copy_of(base.path(), &mount);
    let mut stand_ins: Vec<&String> = copy.left.stand_ins.keys().collect();
    stand_ins.sort();
    assert_eq!(stand_ins.len(), 3, "control: {stand_ins:?}");
    for write in [true, false] {
        assert!(
            copy.accepts("Books/Dune.kepub.epub", write),
            "control: a book file of the copy: {write}"
        );
    }
    assert!(
        copy.accepts("Books/A New Book.kepub.epub", true),
        "control: a new book of a send"
    );

    let refused = |path: &str| {
        for write in [true, false] {
            assert!(
                !copy.accepts(path, write),
                "the write-back must refuse {path:?} (write: {write}): the FAT volume finds a \
                 left-out file or a stand-in under it, or it is below such a folder"
            );
        }
    };
    refused(&format!("Books/{composed}"));
    refused(&format!("Books/{}", composed.to_uppercase()));
    refused(&format!("{composed_folder}/Notes.epub"));
    refused(&format!("{composed_folder}/A New Book.epub"));
    for stand_in in &stand_ins {
        refused(&stand_in.to_uppercase());
        let folder = stand_in.rsplit_once('/').map_or("", |(folder, _)| folder);
        if folder != "Books" {
            refused(&format!("{folder}/A New Book.epub"));
        }
    }
}
