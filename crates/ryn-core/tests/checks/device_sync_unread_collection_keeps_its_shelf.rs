//! A collection of a classic Kindle in a form that Readwyn does not read is not an empty
//! collection (`docs/devices/kindle.md`, "Collections"): Device → Readwyn does not know its
//! books, so a library shelf of its name keeps its books, also in a sync that replaces.

#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, SyncDirection, SyncItem};
use ryn_fixtures::kindle::{KindleBook, write_kindle};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "documents/Dune - Frank Herbert.mobi";

/// A library with Dune on `shelves` only, and a classic Kindle with Dune and the
/// collections file `json`.
fn library_and_kindle(shelves: &[&str], json: &str) -> (Env, LibraryId, PathBuf) {
    let env = Env::new();
    let lib = env.imported();
    for old in shelves_of_dune(&env, &lib) {
        env.core.set_shelf(&lib, DUNE, &old, false).unwrap();
    }
    for shelf in shelves {
        env.core.set_shelf(&lib, DUNE, shelf, true).unwrap();
    }
    let kindle = env.paths.mount_roots[0].join("Kindle");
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

/// Dune is on the shelves `shelf` and `Classics`, and the Kindle has the collections file
/// `json`. Checks that a sync from the Kindle that replaces takes Dune off `Classics` only,
/// and that the review has the note about the form.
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
            vec![ryn_kindle::collections::form_note().to_owned()]
        ),
        "the shelves that the review removes, the shelves of the book after the sync, and \
         the notes of the review"
    );
}

#[test]
fn a_book_stays_on_the_shelf_of_a_collection_that_is_a_list() {
    let item = ryn_kindle::collections::path_item(DUNE_PATH);
    let json = format!(r#"{{"Favourites@en-US":["{item}"]}}"#);
    only_classics_goes("Favourites", &json);
}

#[test]
fn a_book_stays_on_the_shelf_of_a_collection_with_damaged_items() {
    let json = r#"{"Favourites@en-US":{"items":"damaged","lastAccess":1}}"#;
    only_classics_goes("Favourites", json);
}

/// The names compare by the shelf that they mean (`docs/security.md`, "Clean text").
#[test]
fn a_book_stays_on_the_shelf_of_such_a_collection_in_another_unicode_form() {
    only_classics_goes("Caf\u{e9}", "{\"Cafe\u{301}@en-US\":[]}");
}

/// Such a collection does not hide a readable collection of the same name in another
/// language.
#[test]
fn a_readable_collection_of_the_same_name_still_gives_its_shelf() {
    let item = ryn_kindle::collections::path_item(DUNE_PATH);
    let json = format!(r#"{{"Favourites@en-US":[],"Favourites@de":{{"items":["{item}"]}}}}"#);
    let (env, lib, kindle) = library_and_kindle(&[], &json);
    env.sync_with(&lib, &kindle, SyncDirection::FromDevice, false);
    assert_eq!(shelves_of_dune(&env, &lib), ["Favourites"]);
}
