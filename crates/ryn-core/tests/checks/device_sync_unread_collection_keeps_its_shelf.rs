use std::fs;
use std::path::PathBuf;

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, SyncDirection, SyncItem};
use ryn_fixtures::kindle::{KindleBook, write_kindle};

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "documents/Dune - Frank Herbert.mobi";
const FORM_NOTE: &str =
    "A collection of the Kindle's file has a form that Readwyn does not change.";

fn library_and_kindle(shelves: &[&str], json: &str) -> (Env, LibraryId, PathBuf) {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.only_shelves(&lib, DUNE, shelves);
    let kindle = env.kindle();
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|book| book.id == 1)
        .unwrap()
        .spec;
    write_kindle(&kindle, &[KindleBook::new(DUNE_PATH, spec, 0x00D0_0E01)]);
    fs::write(kindle.join("system/collections.json"), json).unwrap();
    (env, lib, kindle)
}

fn shelves_of_dune(env: &Env, lib: &LibraryId) -> Vec<String> {
    env.core.book(lib, DUNE).unwrap().row.shelves
}

#[track_caller]
fn only_classics_goes(shelf: &str, json: &str) {
    let (env, lib, kindle) = library_and_kindle(&[shelf, "Classics"], json);
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle, SyncDirection::FromDevice)
        .unwrap();
    let removed: Vec<String> = preview
        .rows
        .into_iter()
        .filter_map(|row| match row.item {
            SyncItem::TargetOnlyShelf { shelf } => Some(shelf),
            _ => None,
        })
        .collect();
    env.sync_with(&lib, &kindle, SyncDirection::FromDevice, false);
    assert_eq!(
        (removed, shelves_of_dune(&env, &lib), preview.notes),
        (
            vec!["Classics".to_owned()],
            vec![shelf.to_owned()],
            vec![FORM_NOTE.to_owned()]
        ),
        "the shelves that the review removes, the shelves of the book after the sync, and \
         the notes of the review of {json}"
    );
}

#[test]
fn a_book_stays_on_the_shelf_of_a_collection_that_does_not_read() {
    let item = ryn_kindle::collections::path_item(DUNE_PATH);
    let list = format!(r#"{{"Favourites@en-US":["{item}"]}}"#);
    only_classics_goes("Favourites", &list);
    let damaged_items = r#"{"Favourites@en-US":{"items":"damaged","lastAccess":1}}"#;
    only_classics_goes("Favourites", damaged_items);
    let other_unicode_form = "{\"Cafe\u{301}@en-US\":[]}";
    only_classics_goes("Caf\u{e9}", other_unicode_form);
}

#[test]
fn a_readable_collection_of_the_same_name_still_gives_its_shelf() {
    let item = ryn_kindle::collections::path_item(DUNE_PATH);
    let json = format!(r#"{{"Favourites@en-US":[],"Favourites@de":{{"items":["{item}"]}}}}"#);
    let (env, lib, kindle) = library_and_kindle(&[], &json);
    env.sync_with(&lib, &kindle, SyncDirection::FromDevice, false);
    assert_eq!(shelves_of_dune(&env, &lib), ["Favourites"]);
}
