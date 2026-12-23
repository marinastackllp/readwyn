//! A book that calibre put on an Android Tolino, with the title of a library book by another
//! author, is another book: a sync brings nothing from it into the library, and a send writes
//! beside its file, never over it.

#[path = "../support/mod.rs"]
mod support;

use std::fs;

use ryn_api::calls::*;
use ryn_api::{BookId, SyncDirection, SyncItem};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_fixtures::kobo::{CalibreDeviceEntry, write_calibre_device_files};
use support::Env;

/// "Emma" by Jane Austen in the library of the fixtures.
const EMMA: BookId = BookId(3);
const OTHER_EMMA: &str = "Books/Emma.epub";
const MARKED: &str = "Emma Woodhouse drove a Mini Cooper to the village.";

/// `authors` are the authors of the book in the list of calibre. calibre can leave them
/// blank: then the author is the one of the EPUB.
fn the_other_emma_stays(authors: &[&str]) {
    let env = Env::new();
    let lib = env.imported();
    let mount = env.paths.mount_roots[0].join("tolino");
    fs::create_dir_all(mount.join(".tolino/cover_images")).unwrap();
    fs::create_dir_all(mount.join("Books")).unwrap();
    let mut spec = BookSpec::new("Emma", "Alexander McCall Smith");
    spec.chapters = vec![vec![MARKED.into()]];
    let other = epub(&spec);
    fs::write(mount.join(OTHER_EMMA), &other).unwrap();
    write_calibre_device_files(
        &mount,
        "main",
        &[CalibreDeviceEntry {
            lpath: OTHER_EMMA.into(),
            uuid: Some("7d0c2f51-2f6e-4f0e-9a51-6f1f0f7f2b11".into()),
            application_id: None,
            title: "Emma".into(),
            authors: authors.iter().map(|a| (*a).to_owned()).collect(),
        }],
    );
    fs::write(
        mount.join("notes.txt"),
        format!(
            "Emma (McCall Smith, Alexander)\nHighlight\u{a0}on page\u{a0}1: \n\"{MARKED}\"\nAdded on\u{a0}09/28/2026 | 13:01\n\n-----------------------------------\n\n"
        ),
    )
    .unwrap();

    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    let added: Vec<&SyncItem> = preview
        .rows
        .iter()
        .map(|row| &row.item)
        .filter(|item| matches!(item, SyncItem::AddHighlight { .. }))
        .collect();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let sent = env.core.send_to_device(&lib, &[EMMA]).unwrap();
    assert_eq!(sent.copied, [EMMA], "{sent:?}");
    assert!(
        fs::read(mount.join(OTHER_EMMA)).unwrap() == other,
        "the send of the library book wrote over the book of the other author"
    );
    assert!(added.is_empty(), "highlights of another book: {added:?}");
    let contents = env.core.device_books(&lib).unwrap();
    assert_eq!(contents.in_library, [EMMA], "{contents:?}");
    assert_eq!(contents.not_in_library.len(), 1, "{contents:?}");
    assert_eq!(
        contents.not_in_library[0].author.as_deref(),
        Some("Alexander McCall Smith")
    );
}

#[test]
fn the_list_of_calibre_names_the_other_author() {
    the_other_emma_stays(&["Alexander McCall Smith"]);
}

#[test]
fn the_list_of_calibre_has_no_author_and_the_epub_names_the_other_author() {
    the_other_emma_stays(&[]);
    the_other_emma_stays(&[""]);
}
