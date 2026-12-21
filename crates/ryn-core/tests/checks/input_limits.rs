//! The limits on what a client or a device gives to the library, through the Backend
//! API (`docs/security.md`): the length of a review, of a shelf name, and of the chapter
//! of a reading position, and the device collections that cannot be library shelves.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    BookId, ErrorKind, LibraryId, ReadingPosition, SyncChoices, SyncDirection, SyncItem,
};
use ryn_core::reading::{MAX_REVIEW, MAX_SHELF_NAME};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, write_calibre_device_files, write_device};
use support::{Env, record_count};

const DUNE: BookId = BookId(1);
const PIRANESI: BookId = BookId(7);
const DUNE_PATH: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";

/// The longest chapter of a reading position: the longest name in a ZIP archive.
const MAX_POSITION_CHAPTER: usize = 65_535;

#[test]
fn a_review_has_at_most_max_review_bytes() {
    let env = Env::new();
    let lib = env.imported();
    let longest = "r".repeat(MAX_REVIEW);
    env.core
        .set_review(&lib, DUNE, Some(longest.clone()))
        .unwrap();
    let error = env
        .core
        .set_review(&lib, DUNE, Some("r".repeat(MAX_REVIEW + 1)))
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    let review = env.core.book(&lib, DUNE).unwrap().review;
    assert_eq!(review.map(|r| r.len()), Some(MAX_REVIEW));
}

#[test]
fn a_shelf_name_has_at_most_max_shelf_name_bytes() {
    let env = Env::new();
    let lib = env.imported();
    let before = env.core.book(&lib, DUNE).unwrap().row.shelves;
    let error = env
        .core
        .set_shelf(&lib, DUNE, &"s".repeat(MAX_SHELF_NAME + 1), true)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(env.core.book(&lib, DUNE).unwrap().row.shelves, before);
    let longest = "s".repeat(MAX_SHELF_NAME);
    env.core.set_shelf(&lib, DUNE, &longest, true).unwrap();
    assert!(
        env.core
            .book(&lib, DUNE)
            .unwrap()
            .row
            .shelves
            .contains(&longest)
    );
}

#[test]
fn a_position_with_a_chapter_too_long_changes_nothing() {
    let env = Env::new();
    let lib = env.imported();
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let before = record_count(&data);
    let position = ReadingPosition {
        chapter: "c".repeat(MAX_POSITION_CHAPTER + 1),
        offset: 0,
    };
    let error = env
        .core
        .set_reading_position(&lib, PIRANESI, &position)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(record_count(&data), before);
    let valid = ReadingPosition {
        chapter: book.chapters[1].clone(),
        offset: 120,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &valid)
        .unwrap();
}

#[test]
fn a_comic_position_with_a_chapter_too_long_turns_no_page() {
    let env = Env::new();
    let lib = env.core.create_library("Comics").unwrap().id;
    let Some(comic) = ryn_test_rules::private::file("corpus/comics/the-lantern-keeper-1.cbz")
    else {
        return;
    };
    let report = env.core.add_books(&lib, &[comic]).unwrap();
    assert_eq!(report.failed, []);
    let book = report.added[0];
    let comic = env.core.open_comic(&lib, book).unwrap();
    assert_eq!(comic.position, None);
    let position = ReadingPosition {
        chapter: "p".repeat(MAX_POSITION_CHAPTER + 1),
        offset: 0,
    };
    let error = env
        .core
        .set_reading_position(&lib, book, &position)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    env.core.close_reader(&lib, book).unwrap();
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.row.percent_read, None);
    assert_eq!(detail.row.status, None);
    assert_eq!(env.core.open_comic(&lib, book).unwrap().position, None);
}

fn kobo_with_collections(env: &Env, collections: &[String]) {
    let mut dune = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    dune.collections = collections.to_vec();
    write_device(&env.kobo(), &[dune]);
    write_calibre_device_files(
        &env.kobo(),
        "main",
        &[CalibreDeviceEntry {
            lpath: DUNE_PATH.into(),
            uuid: Some("00000000-0000-4000-8000-000000000001".into()),
            application_id: Some(1),
            title: "Dune".into(),
            authors: vec![],
        }],
    );
}

fn without_shelves(env: &Env, lib: &LibraryId) {
    for old in env.core.book(lib, DUNE).unwrap().row.shelves {
        env.core.set_shelf(lib, DUNE, &old, false).unwrap();
    }
}

#[test]
fn a_collection_that_cannot_be_a_shelf_does_not_stop_the_sync() {
    let env = Env::new();
    let lib = env.imported();
    without_shelves(&env, &lib);
    kobo_with_collections(
        &env,
        &[
            "Sci-fi".to_owned(),
            "c".repeat(MAX_SHELF_NAME + 1),
            // An exclusive shelf is a status, not a shelf.
            "read".to_owned(),
        ],
    );
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let added: Vec<&SyncItem> = preview
        .rows
        .iter()
        .map(|r| &r.item)
        .filter(|i| matches!(i, SyncItem::AddShelf { .. }))
        .collect();
    assert_eq!(
        added,
        [&SyncItem::AddShelf {
            shelf: "Sci-fi".into()
        }]
    );
    env.core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    assert_eq!(env.core.book(&lib, DUNE).unwrap().row.shelves, ["Sci-fi"]);
}
