//! An author that a book file gives only in the sort form "Last, First" shows and is said
//! as "First Last", and the sort by author still sorts by the last name. The owner decided
//! this on 2026-12-02 (`ryn_parse::names`). The corpus file of Tom Sawyer gives its creator
//! only as "Twain, Mark", and the one of Pride and Prejudice only as "Austen, Jane":
//! without this rule, a library with both forms lists "Austen, Jane" and "Jane Austen" as
//! two authors.

#[path = "../support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, LibraryId, SortKey};
use ryn_fixtures::{BookSpec, books};
use support::Env;

/// The book `name` of the corpus, a private file (`ryn_test_rules::private`). `None` after
/// a skip if the private files are absent: the caller returns.
fn corpus(name: &str) -> Option<PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/{name}"))
}

fn add(env: &Env, library: &LibraryId, path: &Path) -> BookId {
    let report = env.core.add_books(library, &[path.to_owned()]).unwrap();
    assert_eq!(report.failed, []);
    assert_eq!(report.added.len(), 1, "{report:?}");
    report.added[0]
}

fn authors_of(env: &Env, library: &LibraryId, book: BookId) -> Vec<String> {
    env.core
        .list_books(library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|row| row.id == book)
        .expect("the book is in the library")
        .authors
}

#[test]
fn tom_sawyer_is_by_mark_twain_and_sorts_under_twain() {
    let Some(file) = corpus("epub2.0/the-adventures-of-tom-sawyer-pg74wb20090325.epub") else {
        return;
    };
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let sawyer = add(&env, &home, &file);
    assert_eq!(authors_of(&env, &home, sawyer), ["Mark Twain"]);

    // "Zane Grey" sorts before "Mark Twain" by the last name, and after it by the first.
    let grey = env.file(
        "riders.epub",
        &books::epub(&BookSpec::new("Riders of the Purple Sage", "Zane Grey")),
    );
    let riders = add(&env, &home, &grey);
    let query = BookQuery {
        sort: SortKey::Author,
        descending: false,
        ..BookQuery::default()
    };
    let order: Vec<BookId> = env
        .core
        .list_books(&home, &query)
        .unwrap()
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert_eq!(order, [riders, sawyer], "the sort form stays for sorting");

    let facets = env.core.facets(&home).unwrap();
    let names: Vec<&str> = facets.authors.iter().map(|a| a.value.as_str()).collect();
    assert!(names.contains(&"Mark Twain"), "{names:?}");
    assert!(!names.contains(&"Twain, Mark"), "{names:?}");
}

#[test]
fn austen_in_the_sort_form_and_jane_austen_are_one_author() {
    let Some(file) = corpus("epub2.0/pride-and-prejudice-pg1342wb20090324.epub") else {
        return;
    };
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    add(&env, &home, &file);
    let persuasion = env.file(
        "persuasion.epub",
        &books::epub(&BookSpec::new("Persuasion", "Jane Austen")),
    );
    add(&env, &home, &persuasion);
    let facets = env.core.facets(&home).unwrap();
    let austen: Vec<(&str, u32)> = facets
        .authors
        .iter()
        .filter(|a| a.value.contains("Austen"))
        .map(|a| (a.value.as_str(), a.count))
        .collect();
    assert_eq!(austen, [("Jane Austen", 2)]);
}
