#[path = "../support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, BooksEdit, ErrorKind, Filter, LibraryId, NamesChange, ReadingStatus, Shared,
    SortKey,
};
use ryn_fixtures::books::{self, BookSpec};
use support::{Env, record_count};

/// A library with one tiny EPUB for each title, by "Anon", tagged "calibre" as an
/// import from calibre tags it.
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

fn data_folder(env: &Env, lib: &LibraryId) -> PathBuf {
    env.core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| &l.id == lib)
        .unwrap()
        .data_folder
}

fn record_times(data_folder: &Path) -> Vec<String> {
    let mut times = Vec::new();
    let mut stack = vec![data_folder.join("log")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                for line in std::fs::read_to_string(&path).unwrap().lines() {
                    let at = line.find("\"ts\":").unwrap() + 5;
                    let end = at + line[at..].find(',').unwrap();
                    times.push(line[at..end].to_owned());
                }
            }
        }
    }
    times
}

fn tag(name: &str) -> Option<NamesChange> {
    Some(NamesChange::Add(vec![name.into()]))
}

#[test]
fn adding_a_tag_keeps_the_other_tags_of_each_book() {
    let env = Env::new();
    let (lib, ids) = library(&env, &titles(&["A", "B", "C"]));
    let folder = data_folder(&env, &lib);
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

/// Three books, the first two without an author: the stored name is then "Unknown".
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
    let numbered: Vec<(String, String, f64)> = rows
        .iter()
        .map(|r| {
            let series = r.series.clone().unwrap();
            (r.title.clone(), series.name, series.index)
        })
        .collect();
    let expected = [
        ("Emma", 1.0),
        ("Lady Susan", 2.0),
        ("Mansfield Park", 3.0),
        ("Persuasion", 4.0),
        ("Sanditon", 5.0),
    ];
    for ((title, series, index), (want_title, want_index)) in numbered.iter().zip(expected) {
        assert_eq!(title, want_title);
        assert_eq!(series, "Austen’s novels");
        assert_eq!(*index, want_index);
    }
}

#[test]
fn if_one_book_fails_no_book_changes() {
    let env = Env::new();
    let (lib, mut ids) = library(&env, &titles(&["A", "B"]));
    let folder = data_folder(&env, &lib);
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
    let folder = data_folder(&env, &lib);
    let before = record_times(&folder).len();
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
    // Each call is one write: its records share one time.
    let times = record_times(&folder);
    let mut writes = times[before..].to_vec();
    writes.dedup();
    assert_eq!(writes.len(), 5, "{writes:?}");
}

#[test]
fn a_save_of_1000_books_is_quick_and_changes_the_library_once() {
    let env = Env::new();
    let names: Vec<String> = (0..1000).map(|i| format!("Book {i:04}")).collect();
    let (lib, ids) = library(&env, &names);
    let folder = data_folder(&env, &lib);
    let before = record_times(&folder).len();
    let version = env.core.version(Some(&lib)).unwrap();
    let edit = BooksEdit {
        tags: tag("To sort"),
        authors: Some(NamesChange::Replace(vec!["Jane Austen".into()])),
        ..BooksEdit::default()
    };
    // The CPU time (`ryn_test_rules::cpu::measure`). The time of the clock measured the
    // load of the build server too: 2.11 s against a limit of 2 s in 1 of 3 gates on
    // 2026-12-18. The save took 0.76 to 1.15 s of CPU time in 20 runs beside a cold release
    // build, and the CPU time of the same work can move by two times under load
    // (`cpu_tests.rs`). So the budget is three times a quiet run: 3.5 s. A save that writes
    // a record or applies the cache for each book takes many times that.
    let (report, took) =
        ryn_test_rules::cpu::measure(|| env.core.edit_books(&lib, &ids, &edit).unwrap());
    eprintln!("the save of 1,000 books took {took:?}");
    assert!(took < Duration::from_millis(3500), "the save took {took:?}");
    assert_eq!(report.books_changed, 1000);
    assert_eq!(report.records, 2000);
    // One write: every record has the time of that write, so the cache applies them in
    // one transaction and the version of the library changes once.
    let mut writes = record_times(&folder)[before..].to_vec();
    writes.dedup();
    assert_eq!(writes.len(), 1);
    assert_ne!(env.core.version(Some(&lib)).unwrap(), version);
    let row = env.core.book(&lib, ids[999]).unwrap();
    assert_eq!(row.tags, ["calibre", "To sort"]);
    assert_eq!(row.row.authors, ["Jane Austen"]);
    // A new language reads the text of each book for its voice first.
    let before = record_times(&folder).len();
    let start = Instant::now();
    let edit = BooksEdit {
        language: Some(Some("fr".into())),
        ..BooksEdit::default()
    };
    env.core.edit_books(&lib, &ids, &edit).unwrap();
    eprintln!("a new language of 1,000 books took {:?}", start.elapsed());
    let mut writes = record_times(&folder)[before..].to_vec();
    assert_eq!(writes.len(), 2000);
    writes.dedup();
    assert_eq!(writes.len(), 1);
}

fn records_of(data_folder: &Path, skip: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut stack = vec![data_folder.join("log")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                lines.extend(
                    std::fs::read_to_string(&path)
                        .unwrap()
                        .lines()
                        .map(str::to_owned),
                );
            }
        }
    }
    lines.split_off(skip)
}

#[test]
fn a_language_change_writes_the_voices_in_the_same_write() {
    let env = Env::new();
    let (lib, ids) = library(&env, &titles(&["A", "B", "C"]));
    let folder = data_folder(&env, &lib);
    let before = record_times(&folder).len();
    let version = env.core.version(Some(&lib)).unwrap();
    let edit = BooksEdit {
        language: Some(Some("ta".into())),
        ..BooksEdit::default()
    };
    let report = env.core.edit_books(&lib, &ids, &edit).unwrap();
    assert_eq!(report.books_changed, 3);
    let records = records_of(&folder, before);
    let languages = records
        .iter()
        .filter(|r| r.contains("\"languages_set\""))
        .count();
    let voices = records
        .iter()
        .filter(|r| r.contains("\"voice_detected\""))
        .count();
    assert_eq!((languages, voices), (3, 3), "{records:#?}");
    let mut writes = record_times(&folder)[before..].to_vec();
    writes.dedup();
    assert_eq!(writes.len(), 1);
    assert_ne!(env.core.version(Some(&lib)).unwrap(), version);
    for &id in &ids {
        let detail = env.core.book(&lib, id).unwrap();
        assert_eq!(detail.row.languages, ["tam", "eng"]);
        assert_eq!(detail.voice.automatic, None);
    }
}
