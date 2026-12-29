use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, SyncDirection, SyncItem};
use ryn_fixtures::kobo::KoboBook;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";

const COMPOSED: &str = "Caf\u{e9}";
const DECOMPOSED: &str = "Cafe\u{301}";

fn kobo_with_collections(env: &Env, dune: &[&str], other: &[&str]) {
    let names = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect();
    let mut dune_book = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    dune_book.collections = names(dune);
    let mut other_book = KoboBook::new("Nobody/Elsewhere.kepub.epub", "Elsewhere", "Nobody");
    other_book.collections = names(other);
    env.kobo_with_dune(DUNE_PATH, &[dune_book, other_book]);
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

fn replace(env: &Env, lib: &LibraryId, direction: SyncDirection) {
    env.sync_with(lib, &env.kobo(), direction, false);
}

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
    let lib = env.imported_books(&[DUNE]);
    env.only_shelves(&lib, DUNE, &[]);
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
fn a_book_goes_into_the_collection_that_has_the_name_in_another_form() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.only_shelves(&lib, DUNE, &[COMPOSED]);
    kobo_with_collections(&env, &[], &[DECOMPOSED]);
    let added = SyncItem::AddShelf {
        shelf: COMPOSED.into(),
    };
    assert_eq!(shelf_rows(&env, &lib, SyncDirection::ToDevice), [added]);
    replace(&env, &lib, SyncDirection::ToDevice);
    assert_eq!(collections(&env), [(DECOMPOSED.to_owned(), 2)]);
    assert_eq!(shelf_rows(&env, &lib, SyncDirection::ToDevice), []);
    replace(&env, &lib, SyncDirection::ToDevice);
    assert_eq!(
        collections(&env),
        [(DECOMPOSED.to_owned(), 2)],
        "after a second sync"
    );
}

#[test]
fn a_book_leaves_a_collection_whose_name_is_in_another_form() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.only_shelves(&lib, DUNE, &[]);
    kobo_with_collections(&env, &[DECOMPOSED], &[DECOMPOSED]);
    replace(&env, &lib, SyncDirection::ToDevice);
    assert_eq!(collections(&env), [(DECOMPOSED.to_owned(), 1)]);
}
