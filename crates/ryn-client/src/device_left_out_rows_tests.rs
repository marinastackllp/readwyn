//! The review of a sync on a copy names each library book whose file the copy leaves out
//! once (`DeviceCopy::name_left_out`): by the device key of the rows of the review, without
//! a call for each book.

use super::*;
use ryn_api::{BookId, LeftOutKind, LeftOutRow};
use ryn_fixtures::kobo::{KoboBook, write_device};

/// The largest name of the copies of these tests. A test folder cannot hold a name over 255
/// bytes, so a name over this limit stands for a long name of a FAT volume.
const LIMIT: usize = 64;

/// A book file under a CJK name of 84 bytes.
const LONG: &str = "Books/吾輩は猫である吾輩は猫である吾輩は猫である吾輩は猫である.kepub.epub";
const DUNE_PATH: &str = "Books/Dune.kepub.epub";
const TITLE: &str = "吾輩は猫である";
const AUTHOR: &str = "夏目漱石";
const CAT: BookId = BookId(3);
const DUNE: BookId = BookId(1);

/// A copy of a Kobo with Dune and the book file at [`LONG`]. The Kobo has added the long
/// book (its row is in the database) if `added`; else the copy holds a stand-in for it.
fn copy(base: &Path, added: bool) -> DeviceCopy {
    let mount = base.join("KOBOeReader");
    let mut books = vec![KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert")];
    if added {
        books.push(KoboBook::new(LONG, TITLE, AUTHOR));
    }
    write_device(&mount, &books);
    fs::write(mount.join(LONG), b"a book").unwrap();
    DeviceCopy::make_limited(
        &mount,
        &base.join("copies"),
        &base.join("backups"),
        BookFiles::Placeholders,
        LIMIT,
    )
    .unwrap()
}

fn row(kind: LeftOutKind, book: BookId, title: &str, path: Option<&str>) -> LeftOutRow {
    LeftOutRow {
        kind,
        book: Some(book),
        book_title: title.into(),
        text: (kind == LeftOutKind::Highlight).then(|| "a highlight".to_owned()),
        reason: "the reason of the server".into(),
        device_path: path.map(str::to_owned),
    }
}

fn too_long() -> String {
    text!("client-device-name-too-long").to_owned()
}

/// The rows of `book` in `rows`.
fn rows_of(rows: &[LeftOutRow], book: Option<BookId>) -> Vec<&LeftOutRow> {
    rows.iter().filter(|row| row.book == book).collect()
}

#[test]
fn the_device_key_of_a_row_names_the_book_of_the_left_out_file() {
    let base = tempfile::tempdir().unwrap();
    let copy = copy(base.path(), true);
    // The book of the long file has another title in the library; Dune has a highlight
    // without a place in its own file, which the copy holds.
    let mut rows = vec![
        row(LeftOutKind::Book, CAT, "I Am a Cat", Some(LONG)),
        row(LeftOutKind::Highlight, CAT, "I Am a Cat", Some(LONG)),
        row(LeftOutKind::Highlight, DUNE, "Dune", Some(DUNE_PATH)),
    ];
    copy.name_left_out(&mut rows);

    let cat = rows_of(&rows, Some(CAT));
    assert_eq!(cat.len(), 1, "{rows:?}");
    assert_eq!(cat[0].kind, LeftOutKind::Book);
    assert_eq!(cat[0].book_title, "I Am a Cat", "the title in the library");
    assert_eq!(cat[0].reason, too_long());
    assert_eq!(
        rows_of(&rows, Some(DUNE)),
        [&row(LeftOutKind::Highlight, DUNE, "Dune", Some(DUNE_PATH))],
        "the book of a file that the copy holds keeps the rows of the server"
    );
    assert!(rows_of(&rows, None).is_empty(), "{rows:?}");
}

#[test]
fn the_device_key_of_a_stand_in_names_the_book_of_its_left_out_file() {
    let base = tempfile::tempdir().unwrap();
    let copy = copy(base.path(), false);
    let stand_in = copy.left.stand_ins.keys().next().unwrap().clone();
    assert_eq!(copy.left_out_key_of(&stand_in).as_deref(), Some(LONG));
    assert_eq!(copy.left_out_key_of(LONG).as_deref(), Some(LONG));
    assert_eq!(copy.left_out_key_of(DUNE_PATH), None);

    let mut rows = vec![row(LeftOutKind::Highlight, CAT, TITLE, Some(&stand_in))];
    copy.name_left_out(&mut rows);
    let cat = rows_of(&rows, Some(CAT));
    assert_eq!(cat.len(), 1, "{rows:?}");
    assert_eq!(cat[0].reason, too_long());
}

#[test]
fn a_long_device_key_without_a_file_gets_the_row_of_the_client() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    write_device(&mount, &[KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert")]);
    let copy = DeviceCopy::make_limited(
        &mount,
        &base.path().join("copies"),
        &base.path().join("backups"),
        BookFiles::Placeholders,
        LIMIT,
    )
    .unwrap();
    let dune = row(LeftOutKind::Highlight, DUNE, "Dune", Some(DUNE_PATH));
    let mut rows = vec![
        row(LeftOutKind::Book, CAT, "I Am a Cat", Some(LONG)),
        dune.clone(),
    ];
    copy.name_left_out(&mut rows);
    let cat = rows_of(&rows, Some(CAT));
    assert_eq!(cat.len(), 1, "{rows:?}");
    assert_eq!(cat[0].reason, too_long());
    assert_eq!(cat[0].book_title, "I Am a Cat");
    assert_eq!(rows_of(&rows, Some(DUNE)), [&dune]);
}
