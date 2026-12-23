//! A collection of the device and a shelf of the library whose names differ only in the
//! Unicode form of an accented letter are one shelf (`docs/security.md`, "Clean text"): a
//! sync gives no change for them, and a book goes into the collection that the device has.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, SyncChoices, SyncDirection, SyncItem};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, write_calibre_device_files, write_device};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";

/// The name with one code point for the last letter, as the library keeps it.
const COMPOSED: &str = "Caf\u{e9}";
/// The same name with a letter and a combining accent, as another program can write it.
const DECOMPOSED: &str = "Cafe\u{301}";

/// A Kobo with Dune in the collections `dune` and a book that the library does not have in
/// the collections `other`.
fn kobo_with_collections(env: &Env, dune: &[&str], other: &[&str]) {
    let names = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect();
    let mut dune_book = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    dune_book.collections = names(dune);
    let mut other_book = KoboBook::new("Nobody/Elsewhere.kepub.epub", "Elsewhere", "Nobody");
    other_book.collections = names(other);
    write_device(&env.kobo(), &[dune_book, other_book]);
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
}

fn only_shelves(env: &Env, lib: &LibraryId, shelves: &[&str]) {
    for old in shelves_of_dune(env, lib) {
        env.core.set_shelf(lib, DUNE, &old, false).unwrap();
    }
    for shelf in shelves {
        env.core.set_shelf(lib, DUNE, shelf, true).unwrap();
    }
}

fn shelves_of_dune(env: &Env, lib: &LibraryId) -> Vec<String> {
    env.core.book(lib, DUNE).unwrap().row.shelves
}

fn shelf_rows(env: &Env, lib: &LibraryId, direction: SyncDirection) -> Vec<SyncItem> {
    env.preview(lib, direction)
        .rows
        .into_iter()
        .map(|row| row.item)
        .filter(|item| {
            matches!(
                item,
                SyncItem::AddShelf { .. } | SyncItem::TargetOnlyShelf { .. }
            )
        })
        .collect()
}

/// Applies each row of a sync that replaces the target ("Merge" is off).
fn replace(env: &Env, lib: &LibraryId, direction: SyncDirection) {
    let preview = env.preview(lib, direction);
    let choices = SyncChoices {
        merge: false,
        unchecked: Vec::new(),
    };
    env.core
        .apply_device_sync(lib, preview.id, &choices)
        .unwrap();
}

/// The collections of the Kobo that have a book: the name and the number of its books.
fn collections(env: &Env) -> Vec<(String, usize)> {
    let device = ryn_kobo::detect(&env.paths.mount_roots[0]).remove(0);
    let mut books = std::collections::BTreeMap::new();
    for member in device.read_collections().unwrap().unwrap() {
        *books.entry(member.collection).or_default() += 1;
    }
    books.into_iter().collect()
}

#[test]
fn a_book_stays_on_its_shelf_when_the_collection_has_the_name_in_another_form() {
    let env = Env::new();
    let lib = env.imported();
    only_shelves(&env, &lib, &[]);
    kobo_with_collections(&env, &[DECOMPOSED], &[]);
    replace(&env, &lib, SyncDirection::FromDevice);
    assert_eq!(shelves_of_dune(&env, &lib), [COMPOSED]);

    let rows = shelf_rows(&env, &lib, SyncDirection::FromDevice);
    replace(&env, &lib, SyncDirection::FromDevice);
    assert_eq!(
        (shelves_of_dune(&env, &lib), rows),
        (vec![COMPOSED.to_owned()], vec![]),
        "the shelves of the book after a second sync, and the shelf rows of its review"
    );
}

#[test]
fn a_shelf_makes_no_second_collection_of_its_name_in_another_form() {
    let env = Env::new();
    let lib = env.imported();
    only_shelves(&env, &lib, &[COMPOSED]);
    kobo_with_collections(&env, &[DECOMPOSED], &[]);
    assert_eq!(shelf_rows(&env, &lib, SyncDirection::ToDevice), []);
    replace(&env, &lib, SyncDirection::ToDevice);
    assert_eq!(collections(&env), [(DECOMPOSED.to_owned(), 1)]);
}

#[test]
fn a_book_goes_into_the_collection_that_has_the_name_in_another_form() {
    let env = Env::new();
    let lib = env.imported();
    only_shelves(&env, &lib, &[COMPOSED]);
    kobo_with_collections(&env, &[], &[DECOMPOSED]);
    let added = SyncItem::AddShelf {
        shelf: COMPOSED.into(),
    };
    assert_eq!(shelf_rows(&env, &lib, SyncDirection::ToDevice), [added]);
    replace(&env, &lib, SyncDirection::ToDevice);
    assert_eq!(collections(&env), [(DECOMPOSED.to_owned(), 2)]);
    assert_eq!(shelf_rows(&env, &lib, SyncDirection::ToDevice), []);
}

/// Readwyn → Device keeps the exact name of the collection, so it can take the book out.
#[test]
fn a_book_leaves_a_collection_whose_name_is_in_another_form() {
    let env = Env::new();
    let lib = env.imported();
    only_shelves(&env, &lib, &[]);
    kobo_with_collections(&env, &[DECOMPOSED], &[DECOMPOSED]);
    replace(&env, &lib, SyncDirection::ToDevice);
    assert_eq!(collections(&env), [(DECOMPOSED.to_owned(), 1)]);
}
