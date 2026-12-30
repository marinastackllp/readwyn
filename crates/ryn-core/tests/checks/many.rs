use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::support::{Env, START, data_folder, record_count, write_records};
use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, BookQuery, BooksEdit, ErrorKind, Filter, LibraryId, NamesChange,
    ReadingStatus, Shared, SortKey, Timestamp,
};
use ryn_fixtures::books::{self, BookSpec};
use ryn_store::Event;
use ryn_store::log::LogRecord;

fn library(env: &Env, titles: &[String]) -> (LibraryId, Vec<BookId>) {
    let lib = env.core.create_library("Main").unwrap().id;
    let files: Vec<PathBuf> = titles
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let mut spec = BookSpec::new(title, "Anon");
            spec.chapters = vec![vec![format!("Text {i}.")]];
            env.file(&format!("book-{i}.epub"), &books::epub(&spec))
        })
        .collect();
    let report = env.core.add_books(&lib, &files).unwrap();
    assert_eq!(report.added.len(), titles.len());
    let tagged = BooksEdit {
        tags: Some(NamesChange::Replace(vec!["calibre".into()])),
        ..BooksEdit::default()
    };
    env.core.edit_books(&lib, &report.added, &tagged).unwrap();
    (lib, report.added)
}

fn titles(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn records(data_folder: &Path) -> Vec<LogRecord> {
    let segments = ryn_store::log::read_all(&data_folder.join("log")).unwrap();
    segments.into_iter().flat_map(|s| s.records).collect()
}

/// The records of one write have one time: the clock of the test makes a step for each write.
fn writes(records: &[LogRecord]) -> usize {
    records.chunk_by(|a, b| a.ts == b.ts).count()
}

fn tag(name: &str) -> Option<NamesChange> {
    Some(NamesChange::Add(vec![name.into()]))
}

#[test]
fn adding_a_tag_keeps_the_other_tags_of_each_book() {
    let env = Env::new();
    let (lib, ids) = library(&env, &titles(&["A", "B", "C"]));
    let folder = data_folder(&env.core, &lib);
    let records = record_count(&folder);
    let edit = BooksEdit {
        tags: tag("To sort"),
        ..BooksEdit::default()
    };
    let report = env.core.edit_books(&lib, &ids, &edit).unwrap();
    assert_eq!(report.books_changed, 3);
    assert_eq!(report.records, 3);
    assert_eq!(record_count(&folder), records + 3);
    for &id in &ids {
        assert_eq!(
            env.core.book(&lib, id).unwrap().tags,
            ["calibre", "To sort"]
        );
    }
    let report = env.core.edit_books(&lib, &ids, &edit).unwrap();
    assert_eq!(report.books_changed, 0);
    assert_eq!(record_count(&folder), records + 3);
}

fn library_with_two_books_without_author(env: &Env) -> (LibraryId, Vec<BookId>) {
    let (lib, ids) = library(env, &titles(&["A", "B", "C"]));
    let no_author = BooksEdit {
        authors: Some(NamesChange::Replace(Vec::new())),
        ..BooksEdit::default()
    };
    env.core.edit_books(&lib, &ids[..2], &no_author).unwrap();
    assert_eq!(
        env.core.book(&lib, ids[0]).unwrap().row.authors,
        ["Unknown"]
    );
    (lib, ids)
}

#[test]
fn books_without_an_author_share_no_author() {
    let env = Env::new();
    let (lib, ids) = library_with_two_books_without_author(&env);
    let details = env.core.books_details(&lib, &ids[..2]).unwrap();
    assert_eq!(details.authors, Shared::Same(Vec::new()));
    let details = env.core.books_details(&lib, &ids).unwrap();
    assert_eq!(details.authors, Shared::Mixed);
}

#[test]
fn an_added_author_is_the_only_author_of_a_book_without_one() {
    let env = Env::new();
    let (lib, ids) = library_with_two_books_without_author(&env);
    let edit = BooksEdit {
        authors: Some(NamesChange::Add(vec!["Jane Austen".into()])),
        ..BooksEdit::default()
    };
    env.core.edit_books(&lib, &ids, &edit).unwrap();
    let authors = |id| env.core.book(&lib, id).unwrap().row.authors;
    assert_eq!(authors(ids[0]), ["Jane Austen"]);
    assert_eq!(authors(ids[1]), ["Jane Austen"]);
    assert_eq!(authors(ids[2]), ["Anon", "Jane Austen"]);
}

#[test]
fn number_in_order_numbers_a_series_in_title_order() {
    let env = Env::new();
    let (lib, _) = library(
        &env,
        &titles(&[
            "Persuasion",
            "Emma",
            "Sanditon",
            "Mansfield Park",
            "Lady Susan",
        ]),
    );
    let query = BookQuery {
        filter: Filter::default(),
        sort: SortKey::Title,
        descending: false,
        group_series: false,
    };
    let order: Vec<BookId> = env
        .core
        .list_books(&lib, &query)
        .unwrap()
        .iter()
        .map(|r| r.id)
        .collect();
    let edit = BooksEdit {
        series: Some(Some("Austen’s novels".into())),
        number_from: Some(1.0),
        ..BooksEdit::default()
    };
    env.core.edit_books(&lib, &order, &edit).unwrap();
    let rows = env.core.list_books(&lib, &query).unwrap();
    let numbered: Vec<(&str, &str, f64)> = rows
        .iter()
        .map(|r| {
            let series = r.series.as_ref().unwrap();
            (r.title.as_str(), series.name.as_str(), series.index)
        })
        .collect();
    let expected = [
        ("Emma", 1.0),
        ("Lady Susan", 2.0),
        ("Mansfield Park", 3.0),
        ("Persuasion", 4.0),
        ("Sanditon", 5.0),
    ]
    .map(|(title, index)| (title, "Austen’s novels", index));
    assert_eq!(numbered, expected);
}

#[test]
fn if_one_book_fails_no_book_changes() {
    let env = Env::new();
    let (lib, mut ids) = library(&env, &titles(&["A", "B"]));
    let folder = data_folder(&env.core, &lib);
    let records = record_count(&folder);
    ids.push(BookId(999_999));
    let edit = BooksEdit {
        tags: tag("To sort"),
        ..BooksEdit::default()
    };
    let error = env.core.edit_books(&lib, &ids, &edit).unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotFound);
    assert_eq!(record_count(&folder), records);
    assert_eq!(env.core.book(&lib, ids[0]).unwrap().tags, ["calibre"]);
    let edit = BooksEdit {
        tags: tag("To sort"),
        pubdate: Some(Some("yesterday".into())),
        ..BooksEdit::default()
    };
    let error = env.core.edit_books(&lib, &ids[..2], &edit).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(record_count(&folder), records);
}

#[test]
fn the_shared_values_of_the_books_show_mixed_values_where_they_differ() {
    let env = Env::new();
    let (lib, ids) = library(&env, &titles(&["A", "B"]));
    env.core
        .edit_books(
            &lib,
            &ids[..1],
            &BooksEdit {
                publisher: Some(Some("Penguin".into())),
                ..BooksEdit::default()
            },
        )
        .unwrap();
    let shared = env.core.books_details(&lib, &ids).unwrap();
    assert_eq!(shared.books, 2);
    assert_eq!(shared.authors, Shared::Same(vec!["Anon".to_owned()]));
    assert_eq!(shared.tags, Shared::Same(vec!["calibre".to_owned()]));
    assert_eq!(shared.publisher, Shared::Mixed);
    assert_eq!(shared.series, Shared::Same(None));
    assert_eq!(shared.section, Shared::Same(None));
}

#[test]
fn status_shelf_and_remove_change_every_selected_book_in_one_write() {
    let env = Env::new();
    let (lib, ids) = library(&env, &titles(&["A", "B", "C"]));
    let folder = data_folder(&env.core, &lib);
    let before = records(&folder).len();
    env.core
        .set_books_status(&lib, &ids, Some(ReadingStatus::ToRead))
        .unwrap();
    env.core
        .set_books_shelf(&lib, &ids[..2], "Victorian", true)
        .unwrap();
    for &id in &ids {
        assert_eq!(
            env.core.book(&lib, id).unwrap().row.status,
            Some(ReadingStatus::ToRead)
        );
    }
    assert_eq!(
        env.core.book(&lib, ids[0]).unwrap().row.shelves,
        ["Victorian"]
    );
    assert!(env.core.book(&lib, ids[2]).unwrap().row.shelves.is_empty());
    env.core.set_books_status(&lib, &ids, None).unwrap();
    assert_eq!(env.core.book(&lib, ids[1]).unwrap().row.status, None);
    env.core
        .set_books_shelf(&lib, &ids[..2], "Victorian", false)
        .unwrap();
    assert!(env.core.book(&lib, ids[0]).unwrap().row.shelves.is_empty());
    env.core.remove_books(&lib, &ids[..2]).unwrap();
    let left = env.core.list_books(&lib, &BookQuery::default()).unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].id, ids[2]);
    assert_eq!(writes(&records(&folder)[before..]), 5);
}

#[test]
fn a_save_of_many_books_is_quick_and_changes_the_library_once() {
    const BOOKS: u64 = 200;
    let mut env = Env::new();
    let library = env.core.create_library("Main").unwrap();
    let ids: Vec<BookId> = (1..=BOOKS).map(BookId).collect();
    let added: Vec<Event> = ids
        .iter()
        .map(|&book| Event::BookAdded {
            book,
            title: format!("Book {:04}", book.0),
            authors: vec!["Anon".into()],
            added_at: Timestamp(START),
        })
        .collect();
    write_records(&library.data_folder, Timestamp(START), &added);
    env.restart();
    let lib = library.id;
    let version = env.core.version(Some(&lib)).unwrap();
    let edit = BooksEdit {
        tags: tag("To sort"),
        authors: Some(NamesChange::Replace(vec!["Jane Austen".into()])),
        ..BooksEdit::default()
    };
    let (report, took) =
        ryn_test_rules::cpu::measure(|| env.core.edit_books(&lib, &ids, &edit).unwrap());
    eprintln!("the save of {BOOKS} books took {took:?}");
    assert!(took < Duration::from_millis(900), "the save took {took:?}");
    assert_eq!(report.books_changed, 200);
    assert_eq!(report.records, 400);
    let changes = &records(&library.data_folder)[added.len()..];
    assert_eq!(changes.len(), 400);
    assert_eq!(writes(changes), 1, "one write for all the books");
    assert_ne!(env.core.version(Some(&lib)).unwrap(), version);
    let last = env.core.book(&lib, BookId(BOOKS)).unwrap();
    assert_eq!(last.tags, ["To sort"]);
    assert_eq!(last.row.authors, ["Jane Austen"]);
}

#[test]
fn a_language_change_writes_the_voices_in_the_same_write() {
    let env = Env::new();
    let (lib, ids) = library(&env, &titles(&["A", "B", "C"]));
    let folder = data_folder(&env.core, &lib);
    let before = records(&folder).len();
    let version = env.core.version(Some(&lib)).unwrap();
    let edit = BooksEdit {
        language: Some(Some("ta".into())),
        ..BooksEdit::default()
    };
    let report = env.core.edit_books(&lib, &ids, &edit).unwrap();
    assert_eq!(report.books_changed, 3);
    let records = &records(&folder)[before..];
    let count = |is: fn(&Event) -> bool| records.iter().filter(|r| is(&r.event)).count();
    assert_eq!(
        (
            count(|e| matches!(e, Event::LanguagesSet { .. })),
            count(|e| matches!(e, Event::VoiceDetected { .. })),
        ),
        (3, 3),
        "{records:#?}"
    );
    assert_eq!(writes(records), 1);
    assert_ne!(env.core.version(Some(&lib)).unwrap(), version);
    for &id in &ids {
        let detail = env.core.book(&lib, id).unwrap();
        assert_eq!(detail.row.languages, ["tam", "eng"]);
        assert_eq!(detail.voice.automatic, None);
    }
}

/// Two writes could end with the edit in the library and an error that says it is not saved.
#[test]
fn the_edit_of_one_book_writes_its_voice_in_the_same_write() {
    let env = Env::new();
    let (lib, ids) = library(&env, &titles(&["A"]));
    let folder = data_folder(&env.core, &lib);
    let before = records(&folder).len();
    let edit = BookEdit {
        title: Some("B".into()),
        language: Some(Some("ta".into())),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, ids[0], &edit).unwrap();
    let records = &records(&folder)[before..];
    let is_voice = |r: &&LogRecord| matches!(r.event, Event::VoiceDetected { .. });
    assert_eq!(records.iter().filter(is_voice).count(), 1, "{records:#?}");
    assert_eq!(writes(records), 1, "{records:#?}");
    let detail = env.core.book(&lib, ids[0]).unwrap();
    assert_eq!(detail.row.languages, ["tam", "eng"]);
    assert_eq!(detail.voice.automatic, None);
}
