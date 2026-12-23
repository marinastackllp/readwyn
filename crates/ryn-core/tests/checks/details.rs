#[path = "../support/mod.rs"]
mod support;

use std::collections::BTreeMap;

use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId, CoverImage, CoverSource, ErrorKind, LibraryId, SeriesRef};
use ryn_fixtures::books::{self, BookSpec};
use ryn_http::{Method, Response};
use support::{Env, record_count};

/// A library with one EPUB: "Middlemarch (Penguin Classics)" by George Eliot, with an
/// ISBN, a cover in the file, and a page count from the word count.
fn library(env: &Env) -> (LibraryId, BookId) {
    let lib = env.core.create_library("Main").unwrap().id;
    let mut spec = BookSpec::new("Middlemarch (Penguin Classics)", "George Eliot");
    spec.isbn = Some("9780141439549".into());
    spec.publisher = Some("Penguin Classics".into());
    spec.chapters = vec![books::paragraphs(40, 25, "town")];
    spec.cover = Some(books::cover_jpeg([200, 30, 30], [60, 10, 10]));
    let file = env.file("middlemarch.epub", &books::epub(&spec));
    let report = env.core.add_books(&lib, &[file]).unwrap();
    (lib, report.added[0])
}

fn data_folder(env: &Env, lib: &LibraryId) -> std::path::PathBuf {
    env.core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| &l.id == lib)
        .unwrap()
        .data_folder
}

#[test]
fn an_edit_writes_only_the_fields_that_change() {
    let env = Env::new();
    let (lib, book) = library(&env);
    let before = env.core.book(&lib, book).unwrap();
    let records = record_count(&data_folder(&env, &lib));
    let edit = BookEdit {
        title: Some("Middlemarch".into()),
        // The same authors and publisher as stored: no record.
        authors: Some(vec!["George Eliot".into()]),
        publisher: Some(Some("Penguin Classics".into())),
        pubdate: Some(Some("1871".into())),
        series: Some(Some(SeriesRef {
            name: "Eliot's novels".into(),
            index: 7.0,
        })),
        genres: Some(vec!["Classics".into(), "Fiction".into()]),
        tags: Some(vec!["book club".into()]),
        description: Some(Some("A provincial town.".into())),
        ..BookEdit::default()
    };
    let report = env.core.edit_details(&lib, book, &edit).unwrap();
    assert_eq!(
        report.changed_fields,
        [
            "title",
            "series",
            "published",
            "genres",
            "tags",
            "description"
        ]
    );
    assert_eq!(record_count(&data_folder(&env, &lib)), records + 6);
    let after = env.core.book(&lib, book).unwrap();
    assert_eq!(after.row.title, "Middlemarch");
    assert_eq!(after.row.authors, before.row.authors);
    assert_eq!(after.pubdate.as_deref(), Some("1871"));
    assert_eq!(after.row.series.unwrap().index, 7.0);
    assert_eq!(after.genres, ["Classics", "Fiction"]);
    assert_eq!(after.tags, ["book club"]);
    assert_eq!(after.description.as_deref(), Some("A provincial town."));
    let again = env.core.edit_details(&lib, book, &edit).unwrap();
    assert!(again.changed_fields.is_empty());
    assert_eq!(record_count(&data_folder(&env, &lib)), records + 6);
    assert_eq!(
        std::fs::read(&after.files[0].path).unwrap(),
        std::fs::read(&before.files[0].path).unwrap()
    );
}

#[test]
fn a_title_in_any_script_is_kept_exactly_and_cannot_be_empty() {
    let env = Env::new();
    let (lib, book) = library(&env);
    let edit = |title: &str| BookEdit {
        title: Some(title.into()),
        ..BookEdit::default()
    };
    env.core
        .edit_details(&lib, book, &edit("பொன்னியின் செல்வன்"))
        .unwrap();
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.title,
        "பொன்னியின் செல்வன்"
    );
    let error = env.core.edit_details(&lib, book, &edit("  ")).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.title,
        "பொன்னியின் செல்வன்"
    );
}

#[test]
fn authors_are_trimmed_and_no_author_is_unknown() {
    let env = Env::new();
    let (lib, book) = library(&env);
    let authors = |list: &[&str]| BookEdit {
        authors: Some(list.iter().map(|a| a.to_string()).collect()),
        ..BookEdit::default()
    };
    env.core
        .edit_details(
            &lib,
            book,
            &authors(&[" Kalki Krishnamurthy ", "", "Kalki Krishnamurthy"]),
        )
        .unwrap();
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.authors,
        ["Kalki Krishnamurthy"]
    );
    env.core.edit_details(&lib, book, &authors(&[])).unwrap();
    assert_eq!(env.core.book(&lib, book).unwrap().row.authors, ["Unknown"]);
}

#[test]
fn a_typed_page_count_replaces_the_estimate() {
    let env = Env::new();
    let (lib, book) = library(&env);
    let before = env.core.book(&lib, book).unwrap();
    assert_eq!(before.page_count, Some(4));
    assert!(before.page_count_estimated);
    let edit = BookEdit {
        page_count: Some(Some(880)),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, book, &edit).unwrap();
    let after = env.core.book(&lib, book).unwrap();
    assert_eq!(after.page_count, Some(880));
    assert!(!after.page_count_estimated);
}

#[test]
fn a_typed_page_count_that_equals_the_estimate_replaces_it() {
    let env = Env::new();
    let (lib, book) = library(&env);
    assert!(env.core.book(&lib, book).unwrap().page_count_estimated);
    let edit = BookEdit {
        page_count: Some(Some(4)),
        ..BookEdit::default()
    };
    let report = env.core.edit_details(&lib, book, &edit).unwrap();
    assert_eq!(report.changed_fields, ["pages"]);
    let after = env.core.book(&lib, book).unwrap();
    assert_eq!(after.page_count, Some(4));
    assert!(!after.page_count_estimated);
    let again = env.core.edit_details(&lib, book, &edit).unwrap();
    assert!(again.changed_fields.is_empty());
    env.core.count_words(&lib, book).unwrap();
    assert!(!env.core.book(&lib, book).unwrap().page_count_estimated);
}

#[test]
fn the_language_becomes_the_first_and_the_others_stay() {
    let env = Env::new();
    let (lib, book) = library(&env);
    assert_eq!(env.core.book(&lib, book).unwrap().row.languages, ["eng"]);
    let language = |code: Option<&str>| BookEdit {
        language: Some(code.map(str::to_owned)),
        ..BookEdit::default()
    };
    env.core
        .edit_details(&lib, book, &language(Some("tam")))
        .unwrap();
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.languages,
        ["tam", "eng"]
    );
    env.core
        .edit_details(&lib, book, &language(Some("eng")))
        .unwrap();
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.languages,
        ["eng", "tam"]
    );
    env.core.edit_details(&lib, book, &language(None)).unwrap();
    assert!(env.core.book(&lib, book).unwrap().row.languages.is_empty());
}

#[test]
fn identifiers_are_added_changed_and_removed() {
    let env = Env::new();
    let (lib, book) = library(&env);
    let edit = BookEdit {
        identifiers: BTreeMap::from([
            ("goodreads".to_owned(), Some("19089".to_owned())),
            ("isbn".to_owned(), Some("978-0-14-143954-9 ".to_owned())),
        ]),
        ..BookEdit::default()
    };
    let report = env.core.edit_details(&lib, book, &edit).unwrap();
    // The ISBN is the same once its hyphens and spaces go.
    assert_eq!(report.changed_fields, ["goodreads identifier"]);
    let detail = env.core.book(&lib, book).unwrap();
    let id = |detail: &ryn_api::BookDetail, scheme: &str| detail.identifiers.get(scheme).cloned();
    assert_eq!(id(&detail, "goodreads").as_deref(), Some("19089"));
    assert_eq!(id(&detail, "isbn").as_deref(), Some("9780141439549"));
    let remove = BookEdit {
        identifiers: BTreeMap::from([("isbn".to_owned(), None)]),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, book, &remove).unwrap();
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(id(&detail, "isbn"), None);
    assert_eq!(id(&detail, "goodreads").as_deref(), Some("19089"));
}

#[test]
fn a_cover_comes_from_a_file_the_book_file_or_a_fetch_and_changes_only_on_save() {
    let env = Env::new();
    let (lib, book) = library(&env);
    let stored = env.core.book(&lib, book).unwrap().row.cover_path.unwrap();
    let png = books::cover_jpeg([10, 200, 10], [5, 100, 5]);
    let file = env.file("new cover.jpg", &png);
    let image = env
        .core
        .cover_image(&lib, book, &CoverSource::File(file))
        .unwrap();
    assert_eq!(image.bytes, png);
    assert_eq!(image.extension, "jpg");
    assert!(image.width > 0 && image.height > image.width, "a 2:3 cover");
    let pasted = env
        .core
        .cover_image(&lib, book, &CoverSource::Pasted(png.clone()))
        .unwrap();
    assert_eq!(pasted, image);
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.cover_path.unwrap(),
        stored
    );
    let text = env.file("notes.txt", b"not an image");
    let error = env
        .core
        .cover_image(&lib, book, &CoverSource::File(text))
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    let from_file = env
        .core
        .cover_image(&lib, book, &CoverSource::BookFile)
        .unwrap();
    assert_eq!(from_file.bytes, std::fs::read(&stored).unwrap());
    let set = BookEdit {
        cover: Some(Some(image)),
        ..BookEdit::default()
    };
    assert_eq!(
        env.core
            .edit_details(&lib, book, &set)
            .unwrap()
            .changed_fields,
        ["cover"]
    );
    let cover = env.core.book(&lib, book).unwrap().row.cover_path.unwrap();
    assert_eq!(std::fs::read(cover).unwrap(), png);
    let remove = BookEdit {
        cover: Some(None),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, book, &remove).unwrap();
    assert!(env.core.book(&lib, book).unwrap().row.cover_path.is_none());
    let broken = BookEdit {
        cover: Some(Some(CoverImage {
            bytes: b"nope".to_vec(),
            extension: "png".into(),
            width: 1,
            height: 1,
            origin: ryn_api::CoverOrigin::Chosen,
            replaces: None,
        })),
        ..BookEdit::default()
    };
    assert_eq!(
        env.core.edit_details(&lib, book, &broken).unwrap_err().kind,
        ErrorKind::Invalid
    );
}

#[test]
fn a_lookup_fills_genres_and_never_tags_and_stores_nothing() {
    let env = Env::new();
    let (lib, book) = library(&env);
    let before = env.core.book(&lib, book).unwrap();
    let records = record_count(&data_folder(&env, &lib));
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::ok(
            r#"{"totalItems":1,"items":[{"id":"g1","volumeInfo":{"title":"Middlemarch","description":"A town.","pageCount":880,"categories":["Fiction / Classics"]}}]}"#,
        ),
    );
    let lookup = env.core.lookup_metadata(&lib, book, None).unwrap();
    assert!(lookup.sources_used.contains(&"google".to_owned()));
    assert_eq!(lookup.genres, ["Fiction", "Classics"]);
    assert_eq!(lookup.description.as_deref(), Some("A town."));
    assert_eq!(lookup.page_count, Some(880));
    assert_eq!(
        lookup.identifiers.get("google").map(String::as_str),
        Some("g1")
    );
    assert_eq!(record_count(&data_folder(&env, &lib)), records);
    assert_eq!(env.core.book(&lib, book).unwrap(), before);
}

/// The names of an edit get the clean text rule (`ryn_parse::clean`): an author with a
/// Hangul filler that draws as a blank does not look like another author, and a title with
/// a line break or a direction control shows on one line. The description keeps its
/// characters: it is the text of the book.
#[test]
fn sec_an_edit_stores_its_names_under_the_clean_text_rule() {
    let env = Env::new();
    let (lib, book) = library(&env);
    let edit = BookEdit {
        title: Some("Middle\u{202e}march\n".into()),
        authors: Some(vec![
            "George Eliot".into(),
            "George\u{3164}Eliot".into(),
            "Mary\u{200b} Ann Evans".into(),
        ]),
        publisher: Some(Some("Pen\u{2060}guin".into())),
        series: Some(Some(SeriesRef {
            name: "Eliot\u{feff}'s novels".into(),
            index: 1.0,
        })),
        tags: Some(vec!["book\u{e0041} club".into()]),
        description: Some(Some("\u{202b}A town.\u{202c}\nTwo lines.".into())),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, book, &edit).unwrap();
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.row.title, "Middlemarch");
    assert_eq!(
        detail.row.authors,
        ["George Eliot", "GeorgeEliot", "Mary Ann Evans"]
    );
    assert_eq!(detail.publisher.as_deref(), Some("Penguin"));
    assert_eq!(
        detail.row.series.as_ref().map(|s| s.name.as_str()),
        Some("Eliot's novels")
    );
    assert_eq!(detail.tags, ["book club"]);
    assert_eq!(
        detail.description.as_deref(),
        Some("\u{202b}A town.\u{202c}\nTwo lines.")
    );
}
