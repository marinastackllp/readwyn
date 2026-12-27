use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ryn_api::{BookListState, ErrorKind, Format, Timestamp};
use ryn_http::{Method, Response};
use ryn_store::Event;

use super::*;
use crate::support::{FILES, LIST, SOURCE, TestSources, cover_bytes, entry};

fn add_book(sources: &TestSources, library: &LibraryId, book: u64, epub: &[u8]) {
    ryn_host::with_store(sources.sources(), library, |store| {
        let blob = store.put_blob_bytes(epub, "epub").unwrap();
        store
            .append(vec![
                Event::BookAdded {
                    book: BookId(book),
                    title: format!("Sample Book {book}"),
                    authors: vec!["Ada Sample".to_owned()],
                    added_at: Timestamp(1),
                },
                Event::FormatAdded {
                    book: BookId(book),
                    format: Format::Epub,
                    blob,
                    size: epub.len() as u64,
                    original_name: None,
                },
            ])
            .unwrap();
        Ok(())
    })
    .unwrap();
}

#[test]
fn the_library_names_the_book_of_each_file_that_it_has() {
    let sources = TestSources::new();
    let library = sources.host.add_library("a");
    add_book(&sources, &library, 1, &[1]);
    add_book(&sources, &library, 2, &[2]);
    ryn_host::with_store(sources.sources(), &library, |store| {
        store
            .append(vec![Event::BookRemoved { book: BookId(2) }])
            .unwrap();
        Ok(())
    })
    .unwrap();
    let files: Vec<FileHash> = [3, 2, 1].map(|n| entry(n).epub.sha256).to_vec();
    let books = sources.sources().books_with_files(&library, &files);
    assert_eq!(
        books.unwrap(),
        BTreeMap::from([(entry(1).epub.sha256, BookId(1))])
    );
}

#[test]
fn a_library_out_of_reach_is_an_error_and_not_an_empty_answer() {
    let sources = TestSources::new();
    let gone = LibraryId("gone".to_owned());
    let error = sources.sources().books_with_files(&gone, &[]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[test]
fn sec_a_question_about_too_many_files_never_opens_the_library() {
    let sources = TestSources::new();
    let library = sources.host.add_library("a");
    sources
        .host
        .after_store_calls(0, |_| panic!("the question opened the library"));
    let files = vec![entry(1).epub.sha256; MAX_BOOK_LIST_ENTRIES + 1];
    let error = sources.sources().books_with_files(&library, &files);
    assert_eq!(error.unwrap_err().kind, ErrorKind::Invalid);
}

fn files_under(folder: &Path) -> BTreeSet<PathBuf> {
    let mut files = BTreeSet::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap().flatten() {
            if entry.file_type().unwrap().is_dir() {
                folders.push(entry.path());
            } else {
                files.insert(entry.path());
            }
        }
    }
    files
}

#[test]
fn sec_a_hostile_list_reaches_no_other_host_and_no_other_folder() {
    let sources = TestSources::new();
    let home = sources.host.paths.home.clone();
    let before = files_under(&home);

    let good = serde_json::to_value(entry(1)).unwrap();
    let with = |field: &str, value: serde_json::Value| {
        let mut entry = good.clone();
        entry["id"] = "hostile".into();
        entry[field] = value;
        entry
    };
    let evil = "https://evil.example/x";
    let list = serde_json::json!({
        "version": 1,
        "files": evil,
        "entries": [
            with("id", "../../outside".into()),
            with("cover", serde_json::json!({ "sha256": "../../outside", "size": 9 })),
            with("cover", serde_json::json!({ "sha256": evil, "size": 9 })),
            with("epub", serde_json::json!({ "sha256": "/etc/passwd", "size": 9 })),
            good,
        ],
        "host": "evil.example",
    });
    sources
        .http()
        .on(Method::Get, LIST, Response::ok(list.to_string()));
    let read = sources.sources().book_list(SOURCE).unwrap();
    assert_eq!(read.state, BookListState::Fresh);
    assert_eq!(read.entries, [entry(1)]);

    let cover = &read.entries[0].cover;
    let url = format!("{FILES}{}", cover.sha256.as_str());
    sources
        .http()
        .on(Method::Get, &url, Response::ok(cover_bytes(1)));
    let shown = sources.sources().cover(SOURCE, cover).unwrap().unwrap();

    let folder = sources.host.paths.book_source_folder(SOURCE);
    let written: BTreeSet<PathBuf> = files_under(&home).difference(&before).cloned().collect();
    assert_eq!(
        written,
        BTreeSet::from([folder.join("list.json"), shown.path])
    );
    let urls: Vec<String> = sources
        .http()
        .requests()
        .into_iter()
        .map(|request| request.url)
        .collect();
    assert_eq!(urls, [LIST.to_owned(), url]);
}

#[test]
fn an_unknown_source_is_an_error() {
    let sources = TestSources::new();
    let error = sources.sources().book_list("../other").unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotFound);
    assert!(sources.http().requests().is_empty());
}
