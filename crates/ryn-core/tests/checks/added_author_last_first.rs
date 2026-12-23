//! "Add books" stores an author "Last, First" of a book file as "First Last": Project
//! Gutenberg files give "Thoreau, Henry David" as their `dc:creator`, and the library
//! showed it next to "L. Frank Baum".

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

#[test]
fn an_author_last_first_of_a_book_file_is_stored_first_last() {
    let env = Env::new();
    let files = [
        env.file(
            "walden.epub",
            &books::epub(&BookSpec::new("Walden", "Thoreau, Henry David")),
        ),
        env.file(
            "strength.epub",
            &books::epub(&BookSpec::new(
                "Strength to Love",
                "Martin Luther King, Jr.",
            )),
        ),
        env.file(
            "oz.epub",
            &books::epub(&BookSpec::new(
                "The Wonderful Wizard of Oz",
                "L. Frank Baum",
            )),
        ),
    ];
    let lib = env.core.create_library("Home").unwrap().id;
    let report = env.core.add_books(&lib, &files).unwrap();
    assert_eq!(report.added.len(), 3, "{report:?}");
    let mut authors: Vec<Vec<String>> = report
        .added
        .iter()
        .map(|id| env.core.book(&lib, *id).unwrap().row.authors)
        .collect();
    authors.sort();
    assert_eq!(
        authors,
        [
            vec!["Henry David Thoreau".to_owned()],
            vec!["L. Frank Baum".to_owned()],
            vec!["Martin Luther King, Jr.".to_owned()],
        ]
    );
}

#[test]
fn two_authors_in_one_creator_do_not_become_one_name() {
    let env = Env::new();
    let file = env.file(
        "omens.epub",
        &books::epub(&BookSpec::new("Good Omens", "Terry Pratchett, Neil Gaiman")),
    );
    let lib = env.core.create_library("Home").unwrap().id;
    let report = env.core.add_books(&lib, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    assert_eq!(
        env.core.book(&lib, report.added[0]).unwrap().row.authors,
        ["Terry Pratchett, Neil Gaiman"]
    );
}
