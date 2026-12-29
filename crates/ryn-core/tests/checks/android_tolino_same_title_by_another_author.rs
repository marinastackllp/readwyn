use std::fs;

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, SyncDirection, SyncItem};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_fixtures::kobo::{CalibreDeviceEntry, write_calibre_device_files};

const EMMA: BookId = BookId(3);
const OTHER_EMMA: &str = "Books/Emma.epub";
const MARKED: &str = "Emma Woodhouse drove a Mini Cooper to the village.";

fn the_other_emma_stays(authors_in_calibre_list: &[&str]) {
    let env = Env::new();
    let lib = env.imported_books(&[EMMA]);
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
            authors: authors_in_calibre_list
                .iter()
                .map(|a| (*a).to_owned())
                .collect(),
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
    assert!(
        added.is_empty(),
        "highlights of another book ({authors_in_calibre_list:?}): {added:?}"
    );
    let contents = env.core.device_books(&lib).unwrap();
    assert_eq!(contents.in_library, [EMMA], "{contents:?}");
    assert_eq!(contents.not_in_library.len(), 1, "{contents:?}");
    assert_eq!(
        contents.not_in_library[0].author.as_deref(),
        Some("Alexander McCall Smith")
    );
}

#[test]
fn a_book_of_the_same_title_by_another_author_stays_and_gives_no_highlight() {
    the_other_emma_stays(&["Alexander McCall Smith"]);
    the_other_emma_stays(&[]);
    the_other_emma_stays(&[""]);
}
