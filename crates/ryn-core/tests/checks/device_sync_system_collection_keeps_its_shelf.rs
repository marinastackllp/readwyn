//! A Kobo keeps the collections `Wishlist` and `ReadingList` for itself, and Readwyn does
//! not read them. So Device → Readwyn does not know their books, and a library shelf of
//! such a name keeps its books, also in a sync that replaces.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, SyncDirection, SyncItem};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, write_calibre_device_files, write_device};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";

/// Dune is on the shelves `Wishlist`, `readinglist`, and `Classics`. Checks that a sync
/// from a Kobo with Dune in `collections` that replaces takes it off `Classics` only.
#[track_caller]
fn only_classics_goes(collections: &[&str]) {
    let env = Env::new();
    let lib = env.imported();
    let shelves = || env.core.book(&lib, DUNE).unwrap().row.shelves;
    for old in shelves() {
        env.core.set_shelf(&lib, DUNE, &old, false).unwrap();
    }
    for shelf in ["Wishlist", "readinglist", "Classics"] {
        env.core.set_shelf(&lib, DUNE, shelf, true).unwrap();
    }
    let mut dune = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    dune.collections = collections.iter().map(|&name| name.to_owned()).collect();
    write_device(&env.kobo(), &[dune]);
    write_calibre_device_files(
        &env.kobo(),
        "main",
        &[CalibreDeviceEntry {
            lpath: DUNE_PATH.into(),
            uuid: Some("00000000-0000-4000-8000-000000000001".into()),
            application_id: Some(1),
            title: "Dune".into(),
            authors: vec![],
        }],
    );

    let removed: Vec<String> = env
        .preview(&lib, SyncDirection::FromDevice)
        .rows
        .into_iter()
        .filter_map(|row| match row.item {
            SyncItem::TargetOnlyShelf { shelf } => Some(shelf),
            _ => None,
        })
        .collect();
    env.sync_replacing(&lib);
    let mut kept = shelves();
    kept.sort();
    assert_eq!(
        (removed, kept),
        (
            vec!["Classics".to_owned()],
            vec!["Wishlist".to_owned(), "readinglist".to_owned()]
        ),
        "the shelves that the review removes, and the shelves of the book after the sync"
    );
}

#[test]
fn a_book_stays_on_a_shelf_with_the_name_of_a_system_collection() {
    only_classics_goes(&[]);
}

#[test]
fn a_book_in_the_system_collection_of_the_kobo_stays_on_the_shelf_of_its_name() {
    only_classics_goes(&["Wishlist", "ReadingList"]);
}
