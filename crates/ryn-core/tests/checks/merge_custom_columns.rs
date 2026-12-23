#[path = "../support/mod.rs"]
mod support;

use ryn_api::BookId;
use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_fixtures::calibre::{
    CustomValue, FileFormat, standard_books, standard_columns, write_library,
};
use support::Env;

const NOTE: &str = "Signed by the author at the 1966 Worldcon";

#[test]
fn a_merge_keeps_the_calibre_custom_column_of_the_book_that_goes() {
    let env = Env::new();
    let root = env.home().join("Calibre Library");
    let mut dune = standard_books().into_iter().next().unwrap();
    dune.custom.retain(|(label, _)| label != "source");
    let mut twin = dune.clone();
    twin.id = 2;
    twin.path = "Frank Herbert/Dune (2)".into();
    twin.formats = vec![FileFormat::Mobi];
    twin.custom = vec![("source".into(), CustomValue::Text(NOTE.into()))];
    write_library(&root, &standard_columns(), &[dune, twin]);

    let lib = env.core.import_calibre(Some(root)).unwrap().library.id;
    assert_eq!(
        env.core
            .book(&lib, BookId(2))
            .unwrap()
            .extra
            .get("#source")
            .map(String::as_str),
        Some(NOTE),
        "the import keeps the custom column as `#source`"
    );
    assert!(
        !env.core
            .book(&lib, BookId(1))
            .unwrap()
            .extra
            .contains_key("#source"),
        "the other entry has no value in the column"
    );

    let health = env.core.library_health(&lib).unwrap();
    assert_eq!(health.duplicates.len(), 1, "{:?}", health.duplicates);
    let keep = health.duplicates[0].books[0].row.id;
    assert_eq!(keep, BookId(1));
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep,
                others: vec![BookId(2)],
                files: Vec::new(),
            },
        )
        .unwrap();

    let kept = env.core.book(&lib, keep).unwrap();
    assert_eq!(
        kept.extra.get("#source").map(String::as_str),
        Some(NOTE),
        "the merge lost the calibre custom column `#source` of the book that went: the \
         kept book had no value in it, and compaction deletes the only copy. Extra fields \
         of the kept book: {:?}",
        kept.extra
    );
}
