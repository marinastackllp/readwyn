//! The rename and the delete of a shelf by hand through the calls of the core
//! (`docs/library/view.md`, "The shelves by hand").

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, ErrorKind, Filter, LibraryId, SmartCondition, SmartField, SmartMatch,
    SmartRule, SmartRules, Timestamp,
};
use ryn_store::Event;
use support::{Env, START};

fn events() -> Vec<Event> {
    let mut events = Vec::new();
    for (id, title) in [(1, "Emma"), (2, "Dune"), (3, "Walden")] {
        events.push(Event::BookAdded {
            book: BookId(id),
            title: title.into(),
            authors: vec!["Anon".into()],
            added_at: Timestamp(START),
        });
    }
    let shelf = |id, shelf: &str| Event::ShelfAdded {
        book: BookId(id),
        shelf: shelf.into(),
    };
    events.push(shelf(1, "Victorian"));
    events.push(shelf(2, "Victorian"));
    events.push(shelf(2, "Book club"));
    events.push(shelf(3, "Book club"));
    events
}

fn library(env: &mut Env) -> LibraryId {
    let lib = env.core.create_library("Home library").unwrap();
    support::write_records(&lib.data_folder, Timestamp(START), &events());
    env.restart();
    lib.id
}

/// The shelves by hand of the library, each with its count of books.
fn shelves(env: &Env, lib: &LibraryId) -> Vec<(String, u32)> {
    let mut list: Vec<(String, u32)> = env
        .core
        .facets(lib)
        .unwrap()
        .shelves
        .into_iter()
        .map(|v| (v.value, v.count))
        .collect();
    list.sort();
    list
}

fn shelf(name: &str, count: u32) -> (String, u32) {
    (name.to_owned(), count)
}

fn titles_on(env: &Env, lib: &LibraryId, shelf: &str) -> Vec<String> {
    let query = BookQuery {
        filter: Filter {
            shelf: Some(shelf.to_owned()),
            ..Filter::default()
        },
        sort: ryn_api::SortKey::Title,
        ..BookQuery::default()
    };
    let rows = env.core.list_books(lib, &query).unwrap();
    rows.into_iter().map(|r| r.title).collect()
}

#[test]
fn a_rename_moves_every_book_and_the_old_name_goes() {
    let mut env = Env::new();
    let lib = library(&mut env);
    env.core
        .rename_shelf(&lib, "Victorian", "  Victorian novels ")
        .unwrap();
    assert_eq!(
        shelves(&env, &lib),
        [shelf("Book club", 2), shelf("Victorian novels", 2)]
    );
    assert_eq!(titles_on(&env, &lib, "Victorian novels"), ["Dune", "Emma"]);
    assert!(titles_on(&env, &lib, "Victorian").is_empty());
    env.restart();
    assert_eq!(
        shelves(&env, &lib),
        [shelf("Book club", 2), shelf("Victorian novels", 2)]
    );
}

#[test]
fn a_shelf_keeps_its_own_name_in_another_case() {
    let mut env = Env::new();
    let lib = library(&mut env);
    env.core
        .rename_shelf(&lib, "Victorian", "victorian")
        .unwrap();
    assert_eq!(
        shelves(&env, &lib),
        [shelf("Book club", 2), shelf("victorian", 2)]
    );
    env.core
        .rename_shelf(&lib, "victorian", "victorian")
        .unwrap();
    assert_eq!(titles_on(&env, &lib, "victorian"), ["Dune", "Emma"]);
}

#[test]
fn a_rename_to_a_taken_name_changes_nothing() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let rules = SmartRules {
        matching: SmartMatch::All,
        rules: vec![SmartRule {
            field: SmartField::Status,
            condition: SmartCondition::Is,
            value: "to-read".into(),
        }],
    };
    env.core
        .save_smart_shelf(&lib, None, "Soon", &rules)
        .unwrap();
    for taken in ["book CLUB ", "soon", "read", "  "] {
        let error = env.core.rename_shelf(&lib, "Victorian", taken).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid, "{taken:?}: {error:?}");
    }
    assert_eq!(
        shelves(&env, &lib),
        [shelf("Book club", 2), shelf("Victorian", 2)]
    );
}

#[test]
fn a_delete_takes_every_book_off_and_the_books_stay() {
    let mut env = Env::new();
    let lib = library(&mut env);
    env.core.remove_shelf(&lib, "Book club").unwrap();
    assert_eq!(shelves(&env, &lib), [shelf("Victorian", 2)]);
    assert!(titles_on(&env, &lib, "Book club").is_empty());
    let all = env.core.list_books(&lib, &BookQuery::default()).unwrap();
    assert_eq!(all.len(), 3);
    // A shelf that is gone already changes nothing.
    env.core.remove_shelf(&lib, "Book club").unwrap();
    env.core.rename_shelf(&lib, "Book club", "Club").unwrap();
    assert_eq!(shelves(&env, &lib), [shelf("Victorian", 2)]);
}
