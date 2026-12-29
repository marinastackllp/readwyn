use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, SyncDirection, SyncItem};
use ryn_fixtures::kobo::KoboBook;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";

#[test]
fn a_book_stays_on_a_shelf_with_the_name_of_a_system_collection() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.only_shelves(&lib, DUNE, &["Wishlist", "readinglist", "Classics"]);
    let mut dune = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    // The book is in one of the two system collections, whose name differs from the shelf in case.
    dune.collections = vec!["ReadingList".into()];
    env.kobo_with_dune(DUNE_PATH, &[dune]);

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
    let mut kept = env.core.book(&lib, DUNE).unwrap().row.shelves;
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
