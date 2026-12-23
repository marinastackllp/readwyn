#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::PathBuf;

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

fn clipping(title: &str, text: &str, location: u32) -> String {
    format!(
        "{title}\r\n\
         - Your Highlight on page 4 | Location {location}-{location} | Added on Monday, September 28, 2026 1:{location}:00 AM\r\n\r\n\
         {text}\r\n==========\r\n"
    )
}

/// A Kindle with `Red Rising` as a KFX file and with `clippings`.
fn kindle_with_the_kfx_book(env: &Env, clippings: &[String]) -> PathBuf {
    let mount = env.paths.mount_roots[0].join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    fs::write(
        mount.join("documents/Red Rising_ABCDEF0123456789.kfx"),
        b"\xe0\x01\x00\xea not a MOBI book",
    )
    .unwrap();
    fs::write(mount.join("documents/My Clippings.txt"), clippings.concat()).unwrap();
    mount
}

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
        ryn_text::text!("core-sync-highlights-of-another-book")
    );
}

#[test]
fn a_second_book_of_the_title_on_a_kindle_deletes_no_highlight_of_the_library() {
    for merge in [false, true] {
        let env = Env::new();
        let lib = env.imported();
        let file = env.file("Red Rising - Pierce Brown.epub", &epub(&red_rising()));
        let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
        let clippings = [(FREE, 10), (HOPE, 30)]
            .map(|(text, location)| clipping("Red Rising (Brown, Pierce)", text, location));
        let mount = kindle_with_the_kfx_book(&env, &clippings);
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

/// `My Clippings.txt` keeps the entries of a book that is no longer on the Kindle. A file name
/// can lack a part of the title, so such an entry can also be of the book that is there.
#[test]
fn a_clipping_of_a_removed_book_with_a_longer_title_changes_no_highlight_of_the_library() {
    for merge in [false, true] {
        let env = Env::new();
        let lib = env.imported();
        let file = env.file("Red Rising - Pierce Brown.epub", &epub(&red_rising()));
        let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
        let own = clipping("Red Rising (Brown, Pierce)", FREE, 10);
        let second = clipping("Red Rising (Brown, Pierce)", HOPE, 30);
        let mount = kindle_with_the_kfx_book(&env, &[own.clone(), second]);
        env.sync_at(&lib, &mount, SyncDirection::FromDevice);
        let before = env.core.book(&lib, book).unwrap().annotations;
        assert_eq!(before.len(), 2, "the first sync brought the highlights");

        let of_another = clipping("Red Rising Dawn (Else, Somebody)", "Break the chains.", 20);
        kindle_with_the_kfx_book(&env, &[own, of_another]);
        let review = env
            .core
            .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
            .unwrap();
        names_the_book(&review, book);
        assert_eq!(
            review.unread_highlights,
            [book],
            "a step that deletes the copy must ask first"
        );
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
            "merge: {merge}"
        );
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
    fs::write(mount.join("Books/Red Rising.epub"), epub(&red_rising())).unwrap();
    fs::write(
        mount.join("Books/Favourites/Red Rising.epub"),
        epub(&BookSpec::new("Red Rising", "Another Author")),
    )
    .unwrap();
    fs::write(
        mount.join("notes.txt"),
        format!(
            "Red Rising\nHighlight\u{a0}on page\u{a0}1: \n\"{HOPE}\"\nAdded on\u{a0}09/28/2026 | 13:01\n\n-----------------------------------\n\n"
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
