use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{BookQuery, ErrorKind};

use crate::two_computers::{Computer, small_book};

#[test]
fn a_book_with_a_latin_1_file_name_is_added_with_the_others() {
    let mac = Computer::new();
    let app = mac.app_beside_the_server();
    let library = app.create_library("Books").unwrap().id;
    let book = |name: &[u8], title: &str| -> PathBuf {
        let file = mac.paths().home.join(OsStr::from_bytes(name));
        std::fs::write(&file, ryn_fixtures::books::epub(&small_book(title))).unwrap();
        file
    };
    let files = [
        book(b"Middlemarch.epub", "Middlemarch"),
        book(b"Caf\xE9.epub", "The Cafe"),
    ];
    let report = app.add_books(&library, &files).unwrap();
    assert_eq!((report.added.len(), report.failed), (2, vec![]));
    let rows = app.list_books(&library, &BookQuery::default()).unwrap();
    let mut titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
    titles.sort_unstable();
    assert_eq!(titles, ["Middlemarch", "The Cafe"]);

    let again = app.add_books(&library, &files).unwrap();
    let named: Vec<PathBuf> = again.duplicates.into_iter().map(|(path, _)| path).collect();
    assert_eq!(named, files);
}

#[test]
fn a_calibre_folder_with_a_latin_1_name_is_not_a_lost_connection() {
    let mac = Computer::new();
    let app = mac.app_beside_the_server();
    let folder = mac.paths().home.join(OsStr::from_bytes(b"B\xFCcher"));
    let error = app.scan_calibre(Some(folder)).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{}", error.message);
    assert!(error.message.contains("Rename"), "{}", error.message);
    assert!(app.libraries().is_ok(), "the connection works");
}
