use std::collections::BTreeMap;

use crate::support::{Env, START, data_folder, write_records};
use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, BookQuery, LibraryId, Timestamp};
use ryn_fixtures::books::{self, BookSpec};
use ryn_fixtures::calibre;
use ryn_store::Event;
use ryn_view::edit::EditForm;
use ryn_view::state::ViewState;

const SCHEMES: [(&str, &str); 6] = [
    ("GOOGLE", "google"),
    ("КНИГА", "книга"),
    ("ÉDITEUR", "éditeur"),
    ("ΣΟΦΟΣ", "σοφος"),
    ("İD", "i\u{307}d"),
    ("x-y", "x-y"),
];

fn book_with(env: &Env, lib: &LibraryId, name: &str, scheme: &str) -> BookId {
    let mut spec = BookSpec::new(name, &format!("Writer {name}"));
    spec.chapters = vec![vec![format!("The text of {name}.")]];
    spec.language = format!(
        "en</dc:language><dc:identifier opf:scheme=\"{scheme}\">11</dc:identifier><dc:language>en"
    );
    let file = env.file(&format!("{name}.epub"), &books::epub(&spec));
    env.core.add_books(lib, &[file]).unwrap().added[0]
}

fn identifiers(env: &Env, lib: &LibraryId, book: BookId) -> BTreeMap<String, String> {
    let mut found = env.core.book(lib, book).unwrap().identifiers;
    found.remove("uuid");
    found
}

fn one(scheme: &str, value: &str) -> BTreeMap<String, String> {
    all(&[(scheme, value)])
}

fn all(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    let pairs = pairs.iter();
    pairs.map(|(s, v)| (s.to_string(), v.to_string())).collect()
}

fn message_of_save(env: &Env, lib: &LibraryId, book: BookId, scheme: &str, value: &str) -> String {
    let detail = env.core.book(lib, book).unwrap();
    let mut form = EditForm::new(lib.clone(), &detail, "", None);
    let mut shown = form.values.identifiers.iter_mut();
    shown.find(|(s, _)| s == scheme).expect("the field").1 = value.into();
    let request = form.save_request().unwrap();
    let changes = &request.changes;
    let report = env.core.edit_details(lib, book, changes).unwrap();
    let mut state = ViewState::default();
    state.apply_saved_edit(&report, &request.fields, None);
    state.notices.message.expect("a message")
}

#[test]
fn an_identifier_of_a_file_changes_and_goes_in_each_script() {
    let env = Env::new();
    let lib = env.home_library();
    for (at, (scheme, key)) in SCHEMES.into_iter().enumerate() {
        let book = book_with(&env, &lib, &format!("Volume{at}"), scheme);
        assert_eq!(identifiers(&env, &lib, book), one(key, "11"));
        assert_eq!(
            message_of_save(&env, &lib, book, key, "22"),
            "Saved 1 change."
        );
        assert_eq!(identifiers(&env, &lib, book), one(key, "22"));
        assert_eq!(
            message_of_save(&env, &lib, book, key, ""),
            "Saved 1 change."
        );
        assert_eq!(identifiers(&env, &lib, book), BTreeMap::new(), "{scheme}");
    }
}

fn library_with_an_old_scheme(env: &mut Env) -> (LibraryId, BookId) {
    library_with_stored(env, &[("КНИГА", "11")])
}

fn library_with_stored(env: &mut Env, stored: &[(&str, &str)]) -> (LibraryId, BookId) {
    let lib = env.home_library();
    let book = env.add_new_book(&lib, "old.epub", &BookSpec::new("Old", "A. Writer"));
    let events = stored.iter().map(|(scheme, value)| Event::IdentifierSet {
        book,
        scheme: (*scheme).into(),
        value: Some((*value).into()),
    });
    let events: Vec<Event> = events.collect();
    let folder = data_folder(&env.core, &lib);
    env.core.close_all();
    write_records(&folder, Timestamp(START + 1_000_000), &events);
    env.restart();
    assert_eq!(identifiers(env, &lib, book), all(stored));
    (lib, book)
}

#[test]
fn an_identifier_that_is_stored_with_capitals_changes_and_goes() {
    let mut env = Env::new();
    let (lib, book) = library_with_an_old_scheme(&mut env);
    assert_eq!(
        message_of_save(&env, &lib, book, "КНИГА", "22"),
        "Saved 1 change."
    );
    assert_eq!(identifiers(&env, &lib, book), one("КНИГА", "22"));
    assert_eq!(
        message_of_save(&env, &lib, book, "КНИГА", ""),
        "Saved 1 change."
    );
    assert_eq!(identifiers(&env, &lib, book), BTreeMap::new());
}

#[test]
fn a_merge_keeps_one_identifier_of_two_cases() {
    let mut env = Env::new();
    let (lib, keep) = library_with_an_old_scheme(&mut env);
    let other = book_with(&env, &lib, "Other", "книга");
    let merge = BookMerge {
        keep,
        others: vec![other],
        files: Vec::new(),
        progress: None,
    };
    env.core.merge_duplicates(&lib, &merge).unwrap();
    assert_eq!(identifiers(&env, &lib, keep), one("КНИГА", "11"));
}

#[test]
fn a_merge_takes_one_identifier_of_two_other_books() {
    let mut env = Env::new();
    let (lib, old) = library_with_an_old_scheme(&mut env);
    let new = book_with(&env, &lib, "Other", "книга");
    let keep = env.add_new_book(&lib, "keep.epub", &BookSpec::new("Keep", "B. Writer"));
    let merge = BookMerge {
        keep,
        others: vec![old, new],
        files: Vec::new(),
        progress: None,
    };
    env.core.merge_duplicates(&lib, &merge).unwrap();
    assert_eq!(identifiers(&env, &lib, keep).len(), 1);
}

#[test]
fn a_merge_keeps_both_values_of_one_book_with_two_cases() {
    let two = [("КНИГА", "11"), ("книга", "22")];
    let mut env = Env::new();
    let (lib, other) = library_with_stored(&mut env, &two);
    let keep = env.add_new_book(&lib, "keep.epub", &BookSpec::new("Keep", "B. Writer"));
    let plan = env.core.merge_plan(&lib, keep, &[other]).unwrap();
    let named = plan.identifiers.iter().filter(|s| *s != "uuid");
    assert_eq!(named.collect::<Vec<_>>(), ["КНИГА", "книга"]);
    let merge = BookMerge {
        keep,
        others: vec![other],
        files: Vec::new(),
        progress: None,
    };
    env.core.merge_duplicates(&lib, &merge).unwrap();
    assert_eq!(identifiers(&env, &lib, keep), all(&two));
}

#[test]
fn a_merge_keeps_the_value_of_the_kept_book_before_two_cases() {
    let mut env = Env::new();
    let (lib, other) = library_with_stored(&mut env, &[("КНИГА", "33"), ("книга", "22")]);
    let keep = book_with(&env, &lib, "Keep", "книга");
    let plan = env.core.merge_plan(&lib, keep, &[other]).unwrap();
    assert!(plan.identifiers.iter().all(|s| s == "uuid"));
    let merge = BookMerge {
        keep,
        others: vec![other],
        files: Vec::new(),
        progress: None,
    };
    env.core.merge_duplicates(&lib, &merge).unwrap();
    assert_eq!(identifiers(&env, &lib, keep), one("книга", "11"));
}

#[test]
fn an_import_from_calibre_uses_the_same_key() {
    let env = Env::new();
    let mut books = calibre::standard_books();
    books.truncate(1);
    books[0].identifiers = vec![("КНИГА".into(), "11".into())];
    let root = env.home().join("Calibre Library");
    calibre::write_library(&root, &calibre::standard_columns(), &books);
    let lib = env.core.import_calibre(None).unwrap().library.id;
    let found = env.core.list_books(&lib, &BookQuery::default()).unwrap();
    assert_eq!(identifiers(&env, &lib, found[0].id), one("книга", "11"));
}
