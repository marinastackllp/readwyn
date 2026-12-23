use super::*;

use ryn_fixtures::{calibre, sqlite};

fn library() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    (dir, source)
}

fn description_of(dir: &Path, library: &CalibreLibrary, id: u64) -> (Option<String>, Vec<String>) {
    let index = library
        .books()
        .iter()
        .position(|book| book.id == BookId(id))
        .unwrap();
    let blobs = BlobStore::new(dir.join("blobs"));
    let mut warnings = Vec::new();
    let events = library
        .book_events(index, &blobs, Timestamp(0), &mut warnings)
        .unwrap();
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
    let (before, _) = description_of(dir.path(), &CalibreLibrary::open(&source).unwrap(), 1);
    assert!(before.is_some(), "Dune has a description");

    let library = CalibreLibrary::open(&source).unwrap();
    sqlite::execute(
        &source.join("metadata.db"),
        "INSERT OR REPLACE INTO comments (book, text) VALUES (1, '<p>New</p>');",
    );
    let (description, warnings) = description_of(dir.path(), &library, 1);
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
    sqlite::execute(
        &source.join("metadata.db"),
        &format!("UPDATE comments SET text = printf('%.*c', {size}, 'x') WHERE book = 1;"),
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let (description, warnings) = description_of(dir.path(), &library, 1);
    assert_eq!(description, None);
    assert!(
        warnings.iter().any(|w| w.contains("description")),
        "{warnings:?}"
    );
}
