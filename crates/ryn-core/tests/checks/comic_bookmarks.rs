//! Bookmarks of a comic through the Backend API: a page of the archive in the same record
//! as a place of a book, stored in the log of the library, in page order, and gone with
//! their book (`docs/reading/reader.md`, "Comics").

#[path = "../support/mod.rs"]
mod support;

use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{
    BookId, Bookmark, ComicBook, ErrorKind, FileContent, FileOpening, LibraryId, ReadingPosition,
    Timestamp,
};
use support::{Env, record_count};

/// The comic `name` of `corpus/comics` of the private files (`ryn_test_rules::private`), or
/// `None` after a skip if the private files are absent. The caller returns.
fn corpus(name: &str) -> Option<PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/comics/{name}"))
}

const LANTERN: &str = "the-lantern-keeper-1.cbz";
const HARBOUR: &str = "harbour-sketches.cbt";

/// Adds the comic `name`. `None` after a skip ([`corpus`]).
fn add(env: &Env, lib: &LibraryId, name: &str) -> Option<BookId> {
    let report = env.core.add_books(lib, &[corpus(name)?]).unwrap();
    assert_eq!(report.failed, [], "{name}");
    Some(report.added[0])
}

/// A library with the open comic [`LANTERN`]. `None` after a skip ([`corpus`]).
fn lantern(env: &Env) -> Option<(LibraryId, BookId, ComicBook)> {
    let lib = env.core.create_library("Comics").unwrap().id;
    let book = add(env, &lib, LANTERN)?;
    let comic = env.core.open_comic(&lib, book).unwrap();
    Some((lib, book, comic))
}

fn data_folder(env: &Env) -> PathBuf {
    env.core.libraries().unwrap()[0].data_folder.clone()
}

fn pages(env: &Env, lib: &LibraryId, book: BookId) -> Vec<u32> {
    let comic = env.core.open_comic(lib, book).unwrap();
    env.core.close_reader(lib, book).unwrap();
    comic.bookmarks.iter().map(|b| b.position.offset).collect()
}

#[test]
fn a_page_keeps_its_name_and_its_index_and_has_no_text() {
    let env = Env::new();
    let Some((lib, book, comic)) = lantern(&env) else {
        return;
    };
    assert!(comic.bookmarks.is_empty());
    let before = record_count(&data_folder(&env));
    let position = comic.position_of(3);
    let made = env.core.add_bookmark(&lib, book, &position).unwrap();
    assert_eq!(
        record_count(&data_folder(&env)),
        before + 1,
        "one log record"
    );
    assert_eq!(made.position, position);
    assert_eq!(made.title, None);
    assert_eq!(made.text, "");
    assert_eq!(
        env.core.book(&lib, book).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    assert_eq!(env.core.open_comic(&lib, book).unwrap().bookmarks, [made]);
}

#[test]
fn the_index_of_a_bookmark_is_the_index_of_its_page() {
    let env = Env::new();
    let Some((lib, book, comic)) = lantern(&env) else {
        return;
    };
    let position = ReadingPosition {
        offset: 9,
        ..comic.position_of(3)
    };
    let made = env.core.add_bookmark(&lib, book, &position).unwrap();
    assert_eq!(made.position, comic.position_of(3));
}

#[test]
fn a_bookmark_is_still_there_after_a_restart_and_a_rebuild_of_the_cache() {
    let mut env = Env::new();
    let Some((lib, book, comic)) = lantern(&env) else {
        return;
    };
    let made = env
        .core
        .add_bookmark(&lib, book, &comic.position_of(4))
        .unwrap();
    env.core.close_reader(&lib, book).unwrap();
    env.restart();
    assert_eq!(
        env.core.open_comic(&lib, book).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    env.core.close_reader(&lib, book).unwrap();
    // A new core has the cache closed: the cache files go, and the next core rebuilds them.
    env.restart();
    let cache = env.paths.cache_root.join(&lib.0).join("index.db");
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", cache.display()));
    }
    assert!(!cache.exists());
    env.restart();
    assert_eq!(env.core.open_comic(&lib, book).unwrap().bookmarks, [made]);
    assert!(cache.is_file(), "the cache came back from the log");
}

#[test]
fn the_comic_gets_its_bookmarks_in_page_order() {
    let env = Env::new();
    let Some((lib, book, comic)) = lantern(&env) else {
        return;
    };
    for page in [7, 1, 4] {
        env.core
            .add_bookmark(&lib, book, &comic.position_of(page))
            .unwrap();
    }
    assert_eq!(pages(&env, &lib, book), [1, 4, 7]);
}

#[test]
fn a_bookmark_goes_and_a_second_removal_writes_nothing() {
    let env = Env::new();
    let Some((lib, book, comic)) = lantern(&env) else {
        return;
    };
    let made = env
        .core
        .add_bookmark(&lib, book, &comic.position_of(1))
        .unwrap();
    env.core.remove_bookmark(&lib, book, &made.id).unwrap();
    assert!(env.core.book(&lib, book).unwrap().bookmarks.is_empty());
    let before = record_count(&data_folder(&env));
    env.core.remove_bookmark(&lib, book, &made.id).unwrap();
    assert_eq!(record_count(&data_folder(&env)), before);
}

#[test]
fn a_page_that_the_comic_does_not_have_is_refused() {
    let env = Env::new();
    let Some((lib, book, _)) = lantern(&env) else {
        return;
    };
    let position = ReadingPosition {
        chapter: "no-such-page.jpg".into(),
        offset: 0,
    };
    let error = env.core.add_bookmark(&lib, book, &position).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(env.core.book(&lib, book).unwrap().bookmarks.is_empty());
}

#[test]
fn a_bookmark_that_goes_again_replaces_itself() {
    let env = Env::new();
    let Some((lib, book, comic)) = lantern(&env) else {
        return;
    };
    let bookmark = Bookmark {
        id: "made-offline".into(),
        position: comic.position_of(2),
        title: None,
        text: String::new(),
        created: Timestamp(1_700_000_000_000),
    };
    env.core.put_bookmark(&lib, book, &bookmark).unwrap();
    env.core.put_bookmark(&lib, book, &bookmark).unwrap();
    assert_eq!(env.core.book(&lib, book).unwrap().bookmarks, [bookmark]);
}

#[test]
fn a_comic_that_is_removed_takes_its_bookmarks_with_it() {
    let env = Env::new();
    let Some((lib, book, comic)) = lantern(&env) else {
        return;
    };
    let made = env
        .core
        .add_bookmark(&lib, book, &comic.position_of(1))
        .unwrap();
    env.core.close_reader(&lib, book).unwrap();
    env.core.remove_book(&lib, book).unwrap();
    env.core.compact(&lib).unwrap();
    let mut text = String::new();
    for entry in std::fs::read_dir(data_folder(&env).join("log")).unwrap() {
        text.push_str(&std::fs::read_to_string(entry.unwrap().path()).unwrap());
    }
    assert!(!text.contains(&made.id), "the record of the bookmark goes");
}

/// A merge of duplicates moves the bookmarks. A page that the kept comic has by its name
/// or by its index shows there, and a page that it does not have stays in the list.
#[test]
fn a_merge_moves_the_bookmarks_to_the_kept_comic() {
    let env = Env::new();
    let Some((lib, book, comic)) = lantern(&env) else {
        return;
    };
    let Some(kept) = add(&env, &lib, HARBOUR) else {
        return;
    };
    let made = env
        .core
        .add_bookmark(&lib, book, &comic.position_of(2))
        .unwrap();
    env.core.close_reader(&lib, book).unwrap();
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![book],
                files: Vec::new(),
            },
        )
        .unwrap();
    assert_eq!(
        env.core.book(&lib, kept).unwrap().bookmarks,
        std::slice::from_ref(&made)
    );
    let opened = env.core.open_comic(&lib, kept).unwrap();
    assert_eq!(opened.bookmarks, std::slice::from_ref(&made));
    assert_eq!(opened.marked_page(&made.position), Some(2));
}

#[test]
fn a_comic_file_in_no_library_has_no_bookmark_and_leaves_no_record() {
    let env = Env::new();
    let lib = env.core.create_library("Comics").unwrap().id;
    let before = record_count(&data_folder(&env));
    let Some(lantern) = corpus(LANTERN) else {
        return;
    };
    let FileOpening::Outside(file) = env.core.open_file(&lantern, None).unwrap() else {
        panic!("the file is in no library");
    };
    let FileContent::Comic(comic) = &file.content else {
        panic!("the file is a comic");
    };
    assert!(comic.bookmarks.is_empty());
    assert!(
        env.core
            .add_bookmark(&lib, comic.book, &comic.position_of(1))
            .is_err()
    );
    env.core.close_file(file.id).unwrap();
    assert_eq!(record_count(&data_folder(&env)), before);
}
