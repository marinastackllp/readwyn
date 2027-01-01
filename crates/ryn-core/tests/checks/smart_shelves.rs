use crate::support;

use crate::support::{Env, START};
use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, ErrorKind, Filter, LibraryId, ReadingStatus, SmartCondition as C,
    SmartField as F, SmartMatch, SmartRule, SmartRules, SmartShelf, StatusFilter, Timestamp,
};
use ryn_store::Event;
use ryn_store::StepClock;

fn rule(field: F, condition: C, value: &str) -> SmartRule {
    SmartRule {
        field,
        condition,
        value: value.into(),
    }
}

fn rules(list: Vec<SmartRule>) -> SmartRules {
    SmartRules {
        matching: SmartMatch::All,
        rules: list,
    }
}

fn to_read() -> SmartRules {
    rules(vec![rule(F::Status, C::Is, "to-read")])
}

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
    let status = |id, status| Event::StatusSet {
        book: BookId(id),
        status: Some(status),
        at: None,
    };
    events.push(status(1, ReadingStatus::ToRead));
    events.push(status(2, ReadingStatus::ToRead));
    events.push(status(3, ReadingStatus::Read));
    events.push(Event::GenresSet {
        book: BookId(2),
        genres: vec!["Science Fiction".into()],
    });
    events
}

fn library(env: &mut Env) -> LibraryId {
    let lib = env.core.create_library("Home library").unwrap();
    support::write_records(&lib.data_folder, Timestamp(START), &events());
    env.restart();
    lib.id
}

fn titles(env: &Env, lib: &LibraryId, filter: Filter) -> Vec<String> {
    let query = BookQuery {
        filter,
        sort: ryn_api::SortKey::Title,
        ..BookQuery::default()
    };
    let rows = env.core.list_books(lib, &query).unwrap();
    rows.into_iter().map(|r| r.title).collect()
}

fn on_shelf(id: &str) -> Filter {
    Filter {
        smart_shelves: vec![id.to_owned()],
        ..Filter::default()
    }
}

fn shelves(env: &Env, lib: &LibraryId) -> Vec<SmartShelf> {
    env.core.facets(lib).unwrap().smart_shelves
}

fn save(env: &Env, lib: &LibraryId, name: &str, smart: &SmartRules) -> SmartShelf {
    env.core.save_smart_shelf(lib, None, name, smart).unwrap()
}

#[test]
fn a_smart_shelf_filters_counts_and_shows_as_the_sheet_counted() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let preview = env.core.preview_smart_shelf(&lib, &to_read()).unwrap();
    let shelf = save(&env, &lib, "  To read soon ", &to_read());
    assert_eq!(shelf.name, "To read soon");
    let listed = shelves(&env, &lib);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, shelf.id);
    let list = titles(&env, &lib, on_shelf(&shelf.id));
    assert_eq!(list, ["Dune", "Emma"]);
    assert_eq!(preview.count, 2);
    assert_eq!(listed[0].count, 2);
    assert_eq!(preview.books.len(), 2);
}

#[test]
fn a_book_joins_and_leaves_and_the_count_follows() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let shelf = save(&env, &lib, "Soon", &to_read());
    assert_eq!(shelves(&env, &lib)[0].count, 2);
    env.core
        .set_status(&lib, BookId(1), Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(shelves(&env, &lib)[0].count, 1);
    assert_eq!(titles(&env, &lib, on_shelf(&shelf.id)), ["Dune"]);
    env.core
        .set_status(&lib, BookId(3), Some(ReadingStatus::ToRead))
        .unwrap();
    assert_eq!(shelves(&env, &lib)[0].count, 2);
    assert_eq!(titles(&env, &lib, on_shelf(&shelf.id)), ["Dune", "Walden"]);
}

#[test]
fn a_smart_shelf_survives_a_restart_and_a_compaction_in_a_real_store() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let shelf = save(&env, &lib, "Soon", &to_read());
    env.core.remove_book(&lib, BookId(1)).unwrap();
    env.restart();
    assert_eq!(shelves(&env, &lib)[0].name, "Soon");
    assert_eq!(titles(&env, &lib, on_shelf(&shelf.id)), ["Dune"]);
    env.core.compact(&lib).unwrap();
    env.restart();
    let listed = shelves(&env, &lib);
    assert_eq!(listed[0].rules, to_read());
    assert_eq!(listed[0].count, 1);
    assert_eq!(titles(&env, &lib, on_shelf(&shelf.id)), ["Dune"]);
}

#[test]
fn a_rename_and_new_rules_keep_the_shelf_and_a_delete_keeps_the_books() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let shelf = save(&env, &lib, "Soon", &to_read());
    let read = rules(vec![rule(F::Status, C::Is, "read")]);
    let saved = env
        .core
        .save_smart_shelf(&lib, Some(&shelf.id), "Done", &read)
        .unwrap();
    assert_eq!(saved.id, shelf.id);
    let listed = shelves(&env, &lib);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "Done");
    assert_eq!(titles(&env, &lib, on_shelf(&shelf.id)), ["Walden"]);
    env.core.remove_smart_shelf(&lib, &shelf.id).unwrap();
    assert!(shelves(&env, &lib).is_empty());
    assert_eq!(titles(&env, &lib, Filter::default()).len(), 3);
    env.core.remove_smart_shelf(&lib, &shelf.id).unwrap();
    assert!(titles(&env, &lib, on_shelf(&shelf.id)).is_empty());
    let gone = env
        .core
        .save_smart_shelf(&lib, Some(&shelf.id), "Back", &read)
        .unwrap_err();
    assert_eq!(gone.kind, ErrorKind::NotFound);
}

#[test]
fn a_save_without_a_change_writes_no_record() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let shelf = save(&env, &lib, "Soon", &to_read());
    let folder = env.core.libraries().unwrap()[0].data_folder.clone();
    let before = support::record_count(&folder);
    env.core
        .save_smart_shelf(&lib, Some(&shelf.id), "Soon", &to_read())
        .unwrap();
    assert_eq!(support::record_count(&folder), before);
}

#[test]
fn a_name_belongs_to_one_shelf() {
    let mut env = Env::new();
    let lib = library(&mut env);
    env.core
        .set_shelf(&lib, BookId(1), "Victorian", true)
        .unwrap();
    let shelf = save(&env, &lib, "Soon", &to_read());
    let refused = |id: Option<&str>, name: &str| {
        let error = env
            .core
            .save_smart_shelf(&lib, id, name, &to_read())
            .unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid);
        assert_eq!(error.message, "A shelf has this name.");
    };
    refused(None, "Victorian");
    refused(None, " victorian ");
    refused(None, "SOON");
    let other = save(&env, &lib, "Later", &to_read());
    refused(Some(&other.id), "soon");
    let same = env
        .core
        .save_smart_shelf(&lib, Some(&shelf.id), "SOON", &to_read())
        .unwrap();
    assert_eq!(same.name, "SOON");
    let error = env
        .core
        .set_shelf(&lib, BookId(2), "soon", true)
        .unwrap_err();
    assert_eq!(error.message, "A smart shelf has this name.");
    let error = env
        .core
        .set_books_shelf(&lib, &[BookId(2)], "later", true)
        .unwrap_err();
    assert_eq!(error.message, "A smart shelf has this name.");
    save(&env, &lib, "read", &to_read());
}

#[test]
fn a_shelf_by_hand_with_the_name_of_a_smart_shelf_takes_more_books() {
    let mut env = Env::new();
    let lib = env.core.create_library("Home library").unwrap();
    let mut records = events();
    records.push(Event::ShelfAdded {
        book: BookId(1),
        shelf: "favourites".into(),
    });
    records.push(Event::SmartShelfSet {
        id: "smart-1".into(),
        name: "Favourites".into(),
        rules: to_read(),
    });
    support::write_records(&lib.data_folder, Timestamp(START), &records);
    env.restart();
    let lib = lib.id;

    env.core
        .set_shelf(&lib, BookId(2), " favourites ", true)
        .unwrap();
    env.core
        .set_books_shelf(&lib, &[BookId(3)], "favourites", true)
        .unwrap();
    let by_hand = Filter {
        shelf: Some("favourites".into()),
        ..Filter::default()
    };
    assert_eq!(titles(&env, &lib, by_hand), ["Dune", "Emma", "Walden"]);

    let new_shelf = env
        .core
        .set_shelf(&lib, BookId(2), "FAVOURITES", true)
        .unwrap_err();
    assert_eq!(new_shelf.message, "A smart shelf has this name.");
}

#[test]
fn a_save_needs_a_name_and_complete_rules() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let invalid = |name: &str, smart: &SmartRules| {
        let error = env
            .core
            .save_smart_shelf(&lib, None, name, smart)
            .unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    };
    invalid("   ", &to_read());
    invalid(&"n".repeat(4097), &to_read());
    invalid("No rule", &SmartRules::default());
    invalid("Half a rule", &rules(vec![rule(F::Pages, C::IsUnder, "")]));
    invalid(
        "Too many",
        &rules(vec![rule(F::Pages, C::IsUnder, "1"); 33]),
    );
    let long = rule(F::Other("x".repeat(5000)), C::Is, "1");
    invalid("Too long", &rules(vec![long]));
    assert!(shelves(&env, &lib).is_empty());
    assert!(
        env.core
            .preview_smart_shelf(&lib, &rules(vec![rule(F::Pages, C::IsUnder, "1"); 33]))
            .is_err()
    );
}

#[test]
fn a_rule_of_a_newer_app_stays_through_a_rename_and_matches_no_book() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let newer = rules(vec![rule(F::Other("mood".into()), C::Is, "calm")]);
    let shelf = save(&env, &lib, "Newer", &newer);
    let listed = shelves(&env, &lib).remove(0);
    assert_eq!(listed.count, 0);
    assert!(titles(&env, &lib, on_shelf(&shelf.id)).is_empty());
    env.core
        .save_smart_shelf(&lib, Some(&shelf.id), "Renamed", &listed.rules)
        .unwrap();
    assert_eq!(shelves(&env, &lib)[0].rules, newer);
}

#[test]
fn the_genre_rule_uses_the_primary_genre_of_the_filter_menu() {
    let mut env = Env::new();
    let lib = library(&mut env);
    let id = ryn_api::Genre::ScienceFiction.id();
    let smart = rules(vec![rule(F::Genre, C::Is, id)]);
    let by_filter = Filter {
        genre: Some(id.to_owned()),
        ..Filter::default()
    };
    let shelf = save(&env, &lib, "Far away", &smart);
    assert_eq!(titles(&env, &lib, by_filter), ["Dune"]);
    assert_eq!(titles(&env, &lib, on_shelf(&shelf.id)), ["Dune"]);
    let not = rules(vec![rule(F::Genre, C::IsNot, id)]);
    assert_eq!(env.core.preview_smart_shelf(&lib, &not).unwrap().count, 2);
    assert_eq!(shelves(&env, &lib)[0].count, 1);
}

#[test]
fn a_smart_shelf_combines_with_the_other_filters_and_the_counts_follow() {
    let mut env = Env::new();
    let lib = library(&mut env);
    env.core.set_shelf(&lib, BookId(3), "Woods", true).unwrap();
    let shelf = save(&env, &lib, "Soon", &to_read());
    let both = Filter {
        shelf: Some("Woods".into()),
        ..on_shelf(&shelf.id)
    };
    assert_eq!(titles(&env, &lib, both.clone()), ["Dune", "Emma", "Walden"]);
    let narrowed = Filter {
        status: Some(StatusFilter::Is(ReadingStatus::Read)),
        ..both
    };
    assert_eq!(titles(&env, &lib, narrowed), ["Walden"]);
    let facets = env.core.facets_for(&lib, &on_shelf(&shelf.id)).unwrap();
    assert_eq!(facets.total, 2);
    let read = facets
        .statuses
        .iter()
        .find(|(s, _)| *s == ReadingStatus::ToRead);
    assert_eq!(read.unwrap().1, 2);
    let total: u32 = facets.genres.iter().map(|g| g.count).sum();
    assert_eq!(total, 2, "the genres follow the shelf: {:?}", facets.genres);
}

#[test]
fn a_smart_shelf_is_no_shelf_of_a_book() {
    let mut env = Env::new();
    let lib = library(&mut env);
    save(&env, &lib, "Soon", &to_read());
    assert!(env.core.facets(&lib).unwrap().shelves.is_empty());
    assert!(
        env.core
            .book(&lib, BookId(1))
            .unwrap()
            .row
            .shelves
            .is_empty()
    );
}

#[test]
fn the_days_of_a_rule_move_with_the_clock_without_a_change_of_the_library() {
    let clock = StepClock::at(START, 1);
    let mut env = Env::with_clock(clock.clone());
    let lib = env.core.create_library("Home library").unwrap();
    support::write_records(&lib.data_folder, Timestamp(START), &events());
    env.core = Env::core_with_clock(
        &env.paths,
        &env.http,
        &env.secrets,
        &env.dictionaries,
        clock.clone(),
    );
    let lib = lib.id;
    env.core.record_progress(&lib, BookId(1), 10.0).unwrap();
    let smart = rules(vec![rule(F::LastRead, C::InLastDays, "30")]);
    let shelf = save(&env, &lib, "Lately", &smart);
    assert_eq!(shelves(&env, &lib)[0].count, 1);
    clock.advance(29 * 86_400);
    assert_eq!(shelves(&env, &lib)[0].count, 1);
    clock.advance(2 * 86_400);
    assert_eq!(
        shelves(&env, &lib)[0].count,
        0,
        "the count of the Filter menu"
    );
    assert!(titles(&env, &lib, on_shelf(&shelf.id)).is_empty());
    assert_eq!(env.core.preview_smart_shelf(&lib, &smart).unwrap().count, 0);
}
