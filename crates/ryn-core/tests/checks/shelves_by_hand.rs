use crate::support;

use crate::support::{Env, START};
use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, ErrorKind, Filter, LibraryId, SmartCondition, SmartField, SmartMatch,
    SmartRule, SmartRules, Timestamp,
};
use ryn_store::Event;
use ryn_view::library::LibraryState;
use ryn_view::open_stores::OpenStores;
use ryn_view::smart::{SmartForm, actions};
use ryn_view::state::FacetKind;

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

fn shelf_rule(condition: SmartCondition, shelf: &str) -> SmartRules {
    SmartRules {
        matching: SmartMatch::All,
        rules: vec![SmartRule {
            field: SmartField::Shelf,
            condition,
            value: shelf.into(),
        }],
    }
}

fn smart_shelves(env: &Env, lib: &LibraryId) -> Vec<(String, String, u32)> {
    let shelves = env.core.facets(lib).unwrap().smart_shelves;
    shelves
        .into_iter()
        .map(|s| (s.name, s.rules.rules[0].value.clone(), s.count))
        .collect()
}

#[test]
fn a_rename_changes_the_rules_of_the_smart_shelves_that_name_the_shelf() {
    let mut env = Env::new();
    let lib = library(&mut env);
    for (name, rules) in [
        ("In", shelf_rule(SmartCondition::Is, "Victorian")),
        ("Out", shelf_rule(SmartCondition::IsNot, "Victorian")),
        ("Other shelf", shelf_rule(SmartCondition::Is, "Book club")),
        (
            "Tag",
            SmartRules {
                matching: SmartMatch::Any,
                rules: vec![SmartRule {
                    field: SmartField::Tag,
                    condition: SmartCondition::IsNot,
                    value: "Victorian".into(),
                }],
            },
        ),
    ] {
        env.core.save_smart_shelf(&lib, None, name, &rules).unwrap();
    }
    let expected = |shelf: &str| {
        [
            ("In", shelf, 2),
            ("Other shelf", "Book club", 2),
            ("Out", shelf, 1),
            ("Tag", "Victorian", 3),
        ]
        .map(|(name, value, count)| (name.to_owned(), value.to_owned(), count))
    };
    assert_eq!(smart_shelves(&env, &lib), expected("Victorian"));
    let mut old = "Victorian";
    for new in ["Victorian novels", "victorian NOVELS"] {
        env.core.rename_shelf(&lib, old, new).unwrap();
        assert_eq!(smart_shelves(&env, &lib), expected(new));
        old = new;
    }
    env.restart();
    assert_eq!(smart_shelves(&env, &lib), expected(old));
}

#[test]
fn a_rename_of_a_shelf_without_books_changes_no_rule() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let rules = shelf_rule(SmartCondition::IsNot, "Victorian");
    env.core
        .save_smart_shelf(&lib, None, "Out", &rules)
        .unwrap();
    env.core.remove_shelf(&lib, "Victorian").unwrap();
    env.core
        .rename_shelf(&lib, "Victorian", "Victorian novels")
        .unwrap();
    assert_eq!(
        smart_shelves(&env, &lib),
        [("Out".to_owned(), "Victorian".to_owned(), 3)]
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
    env.core.remove_shelf(&lib, "Book club").unwrap();
    env.core.rename_shelf(&lib, "Book club", "Club").unwrap();
    assert_eq!(shelves(&env, &lib), [shelf("Victorian", 2)]);
}

#[test]
fn a_shelf_stored_with_decomposed_accents_goes_off_its_books() {
    let mut env = Env::new();
    let lib = env.core.create_library("Home library").unwrap();
    let stored = "Cafe\u{301} Zoo";
    let mut records = events();
    for book in [1, 2] {
        records.push(Event::ShelfAdded {
            book: BookId(book),
            shelf: stored.into(),
        });
    }
    support::write_records(&lib.data_folder, Timestamp(START), &records);
    env.restart();
    let lib = lib.id;
    let shown = |book| env.core.book(&lib, BookId(book)).unwrap().row.shelves;
    assert!(shown(1).iter().any(|name| name == stored), "{:?}", shown(1));

    env.core.set_shelf(&lib, BookId(1), stored, false).unwrap();
    assert_eq!(shown(1), ["Victorian"]);
    env.core
        .set_books_shelf(&lib, &[BookId(1), BookId(2)], stored, false)
        .unwrap();
    assert_eq!(shown(2), ["Book club", "Victorian"]);
}

#[test]
fn a_shelf_of_calibre_with_decomposed_accents_is_the_shelf_that_i_add_a_book_to() {
    let env = Env::new();
    let root = env.calibre_books(&[BookId(1), BookId(3)]);
    let db = rusqlite::Connection::open(root.join("metadata.db")).unwrap();
    let column: i64 = db
        .query_row(
            "SELECT id FROM custom_columns WHERE label = 'goodreads_shelves'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    db.execute(
        &format!("UPDATE custom_column_{column} SET value = ?1 WHERE value = 'owned'"),
        ["Cafe\u{301} Zoo"],
    )
    .unwrap();
    drop(db);
    let lib = env.core.import_calibre(None).unwrap().library.id;
    let cafes = || -> Vec<(String, u32)> {
        let mut all = shelves(&env, &lib);
        all.retain(|(name, _)| name.starts_with("Caf"));
        all
    };
    let before = cafes();
    let [(name, count)] = before.as_slice() else {
        panic!("{before:?}");
    };

    env.core.set_shelf(&lib, BookId(3), name, true).unwrap();
    assert_eq!(cafes(), [shelf("Caf\u{e9} Zoo", count + 1)]);
}

#[test]
fn a_chosen_shelf_keeps_its_books_after_a_rename_to_a_pasted_name() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let mut old = "Victorian".to_owned();
    for typed in ["Cafe\u{301}", "Zoo\tCaf\u{e9}\u{200b}"] {
        let mut state = LibraryState::default();
        state.toggle_facet(FacetKind::Shelf, &old);
        let mut form = state.open_smart_sheet(SmartForm::of_hand_shelf(&old));
        form.name = typed.into();
        let facets = env.core.facets(&lib).unwrap();
        let request = form.rename_request(lib.clone(), &facets).unwrap();
        actions::begin_rename_shelf(&OpenStores::default(), request.clone())
            .store(&env.core)
            .unwrap();
        state.apply_rename_shelf(&request.shelf, &request.name);
        let rows = env.core.list_books(&lib, &state.query).unwrap();
        let mut titles: Vec<String> = rows.into_iter().map(|r| r.title).collect();
        titles.sort();
        assert_eq!(titles, ["Dune", "Emma"], "{typed:?}");
        old = request.name;
    }
}
