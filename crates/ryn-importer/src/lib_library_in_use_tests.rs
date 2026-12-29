use super::*;

use super::support::{change, events_of, library};
use ryn_fixtures::sqlite;

fn description_of(dir: &Path, library: &CalibreLibrary) -> (Option<String>, Vec<String>) {
    let (events, warnings) = events_of(dir, library, 1);
    let description = events.into_iter().find_map(|event| match event {
        Event::DescriptionSet { description, .. } => description,
        _ => None,
    });
    (description, warnings)
}

fn titles(library: &CalibreLibrary) -> Vec<String> {
    library.books().iter().map(|b| b.title.clone()).collect()
}

#[test]
fn a_description_that_calibre_replaces_during_the_import_arrives() {
    let (dir, source) = library();
    let (before, _) = description_of(dir.path(), &CalibreLibrary::open(&source).unwrap());
    assert!(before.is_some(), "Dune has a description");

    let library = CalibreLibrary::open(&source).unwrap();
    change(
        &source,
        "INSERT OR REPLACE INTO comments (book, text) VALUES (1, '<p>New</p>');",
    );
    let (description, warnings) = description_of(dir.path(), &library);
    assert_eq!(
        description, before,
        "Dune lost its description, with the warnings {warnings:?}"
    );
}

#[test]
fn a_change_that_calibre_did_not_finish_is_not_imported() {
    let (_dir, source) = library();
    let before = titles(&CalibreLibrary::open(&source).unwrap());
    let database = source.join("metadata.db");
    sqlite::write_hot_journal(&database, "UPDATE books SET title = 'Half written';");
    let journal = source.join("metadata.db-journal");
    let files = || [&database, &journal].map(|file| std::fs::read(file).unwrap());
    let there = files();

    assert_eq!(titles(&CalibreLibrary::open(&source).unwrap()), before);
    assert!(files() == there, "the import changed the calibre library");
}

#[test]
fn a_description_that_does_not_read_gives_a_warning() {
    let (dir, source) = library();
    let size = MAX_VALUE_BYTES + 1;
    change(
        &source,
        &format!("UPDATE comments SET text = printf('%.*c', {size}, 'x') WHERE book = 1;"),
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let (description, warnings) = description_of(dir.path(), &library);
    assert_eq!(description, None);
    assert!(
        warnings.iter().any(|w| w.contains("description")),
        "{warnings:?}"
    );
}
