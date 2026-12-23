//! Two books on an e-reader with one title: an entry of `My Clippings.txt` of a Kindle, or
//! of `notes.txt` of an Android Tolino, names its book only by the title, so it goes to
//! neither book. The entries are still on the device: a sync deletes no highlight of the
//! library, also with replace, and the review names the book.

#[path = "../support/mod.rs"]
mod support;

use std::fs;

use ryn_api::calls::*;
use ryn_api::{BookId, LeftOutKind, SyncChoices, SyncDirection, SyncItem, SyncPreview};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_fixtures::kindle::kindle_mobi;
use support::Env;

const FREE: &str = "I live for the dream that my children will be born free.";
const HOPE: &str = "Hope is a dangerous thing.";

fn red_rising() -> BookSpec {
    let mut spec = BookSpec::new("Red Rising", "Pierce Brown");
    spec.chapters = vec![vec![FREE.into(), "Break the chains.".into(), HOPE.into()]];
    spec
}

/// Asserts that `review` names `book` once as a book whose highlights stay out.
fn names_the_book(review: &SyncPreview, book: BookId) {
    let named: Vec<_> = review
        .left_out_rows
        .iter()
        .filter(|row| row.book == Some(book))
        .collect();
    assert_eq!(named.len(), 1, "{:?}", review.left_out_rows);
    assert_eq!(named[0].kind, LeftOutKind::Book);
    assert_eq!(
        named[0].reason,
        ryn_text::text!("core-sync-highlights-left-out")
    );
}

#[test]
fn a_second_book_of_the_title_on_a_kindle_deletes_no_highlight_of_the_library() {
    for merge in [false, true] {
        let env = Env::new();
        let lib = env.imported();
        let file = env.file("Red Rising - Pierce Brown.epub", &epub(&red_rising()));
        let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
        let mount = env.paths.mount_roots[0].join("Kindle");
        fs::create_dir_all(mount.join("documents")).unwrap();
        fs::create_dir_all(mount.join("system")).unwrap();
        fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
        fs::write(
            mount.join("documents/Red Rising_ABCDEF0123456789.kfx"),
            b"\xe0\x01\x00\xea not a MOBI book",
        )
        .unwrap();
        let clippings = [(FREE, 10), (HOPE, 30)].map(|(text, location)| {
            format!(
                "Red Rising (Brown, Pierce)\r\n\
                 - Your Highlight on page 4 | Location {location}-{location} | Added on Monday, September 28, 2026 1:{location}:00 AM\r\n\r\n\
                 {text}\r\n==========\r\n"
            )
        });
        fs::write(mount.join("documents/My Clippings.txt"), clippings.concat()).unwrap();
        env.sync_at(&lib, &mount, SyncDirection::FromDevice);
        let before = env.core.book(&lib, book).unwrap().annotations;
        assert_eq!(before.len(), 2, "the first sync brought the highlights");

        fs::write(
            mount.join("documents/Red Rising.azw3"),
            kindle_mobi(&red_rising(), 0x00D0_0E77),
        )
        .unwrap();
        let review = env
            .core
            .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
            .unwrap();
        let choices = SyncChoices {
            merge,
            unchecked: Vec::new(),
        };
        env.core
            .apply_device_sync(&lib, review.id, &choices)
            .unwrap();
        assert_eq!(
            env.core.book(&lib, book).unwrap().annotations,
            before,
            "each highlight is still in `My Clippings.txt` (merge: {merge})"
        );
        names_the_book(&review, book);
    }
}

#[test]
fn the_review_of_an_android_tolino_names_a_book_whose_title_is_there_twice() {
    let env = Env::new();
    let lib = env.imported();
    let file = env.file("Red Rising - Pierce Brown.epub", &epub(&red_rising()));
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let mount = env.paths.mount_roots[0].join("tolino");
    fs::create_dir_all(mount.join(".tolino/cover_images")).unwrap();
    fs::create_dir_all(mount.join("Books/Favourites")).unwrap();
    for path in ["Books/Red Rising.epub", "Books/Favourites/Red Rising.epub"] {
        fs::write(mount.join(path), epub(&red_rising())).unwrap();
    }
    fs::write(
        mount.join("notes.txt"),
        format!(
            "Red Rising (Brown, Pierce)\nHighlight\u{a0}on page\u{a0}1: \n\"{HOPE}\"\nAdded on\u{a0}09/28/2026 | 13:01\n\n-----------------------------------\n\n"
        ),
    )
    .unwrap();
    let review = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert!(
        !review
            .rows
            .iter()
            .any(|row| matches!(row.item, SyncItem::AddHighlight { .. })),
        "{:?}",
        review.rows
    );
    names_the_book(&review, book);
}
