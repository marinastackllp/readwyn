use std::fmt::Write as _;
use std::fs;
use std::time::Duration;

use ryn_fixtures::kobo::write_device;
use ryn_kobo::detect;

const FILES: usize = 5_000;

const ENTRIES: usize = 40_000;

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
    write!(
        calibre,
        r#",{{"lpath":"Books/f0000007.epub","title":"Seven"}}"#
    )
    .unwrap();
    calibre.push(']');
    fs::write(mount.join("metadata.calibre"), calibre).unwrap();
    let device = detect(root.path()).remove(0);

    let books = ryn_test_rules::cpu::within(
        Duration::from_secs(2),
        &format!(
            "the list of a Kobo with {FILES} book files that it has not imported and a \
             `metadata.calibre` of {ENTRIES} entries"
        ),
        move || device.list_books(),
    )
    .unwrap_or_else(|error| panic!("the list failed: {error}"));
    assert_eq!(books.len(), FILES, "each file is a book");
    for (path, title) in [
        ("Books/f0000007.epub", "Seven"),
        ("Books/f0000008.epub", "f0000008"),
    ] {
        let book = books.iter().find(|b| b.path == path);
        assert_eq!(book.map(|b| b.title.as_str()), Some(title), "{path}");
    }
}
