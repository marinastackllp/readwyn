use std::path::PathBuf;

use crate::support::{Env, record_count};
use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, ComicBook, ErrorKind, FileContent, FileOpening, LibraryId, ReadingPosition};

fn corpus(name: &str) -> Option<PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/comics/{name}"))
}

const LANTERN: &str = "the-lantern-keeper-1.cbz";
const HARBOUR: &str = "harbour-sketches.cbt";

fn add(env: &Env, lib: &LibraryId, name: &str) -> Option<BookId> {
    let report = env.core.add_books(lib, &[corpus(name)?]).unwrap();
    assert_eq!(report.failed, [], "{name}");
    Some(report.added[0])
}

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
    // A new core has the cache closed, so the cache files can go.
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
    assert!(pages(&env, &lib, book).is_empty());
}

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
