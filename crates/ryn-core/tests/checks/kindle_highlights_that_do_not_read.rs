//! A book of a Kindle whose file of highlights is there but does not read: the sync deletes
//! no highlight of the book from the library, also with replace, and the review names the
//! book (`docs/devices/kindle.md`, "A sync that stops").

#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{
    Annotation, BookId, LeftOutKind, LibraryId, SyncChoices, SyncDirection, SyncItem, SyncPreview,
};
use ryn_fixtures::kindle::{
    KindleBook, KrdsHighlight, MbpEntry, kindle_mbp, kindle_mobi, krds_annotations, write_kindle,
};
use support::Env;

const DUNE: BookId = BookId(1);

fn kindle(env: &Env) -> PathBuf {
    env.paths.mount_roots[0].join("Kindle")
}

fn dune(path: &str) -> KindleBook {
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 1)
        .unwrap()
        .spec;
    KindleBook::new(path, spec, 0x00D0_0E01)
}

fn range(book: &KindleBook, chapter: usize) -> (u32, u32, String) {
    let text = book.spec.chapters[chapter][1].clone();
    let start = book.html().find(text.as_str()).unwrap() as u32;
    (start, start + text.len() as u32, text)
}

/// The highlights of Dune in the library, by their ID.
fn highlights(env: &Env, lib: &LibraryId) -> Vec<Annotation> {
    let mut found = env.core.book(lib, DUNE).unwrap().annotations;
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

fn preview(env: &Env, lib: &LibraryId) -> SyncPreview {
    env.core
        .preview_device_sync(lib, &kindle(env), SyncDirection::FromDevice)
        .unwrap()
}

/// Reviews and applies Device → Readwyn with `merge` after the file of the highlights was
/// damaged: every highlight of the library stays as it is, and the review names the book.
fn a_sync_keeps_the_highlights(env: &Env, lib: &LibraryId, merge: bool) {
    let before = highlights(env, lib);
    assert_eq!(before.len(), 2, "the first sync brought the highlights");
    let review = preview(env, lib);
    let deleted: Vec<&SyncItem> = review
        .rows
        .iter()
        .map(|row| &row.item)
        .filter(|item| matches!(item, SyncItem::TargetOnlyHighlight { .. }))
        .collect();
    assert!(
        deleted.is_empty(),
        "highlights that do not read are not highlights that the Kindle deleted: {deleted:?}"
    );
    let choices = SyncChoices {
        merge,
        unchecked: Vec::new(),
    };
    env.core
        .apply_device_sync(lib, review.id, &choices)
        .unwrap();
    assert_eq!(highlights(env, lib), before);
    let named: Vec<_> = review
        .left_out_rows
        .iter()
        .filter(|row| row.book == Some(DUNE))
        .collect();
    assert_eq!(named.len(), 1, "{:?}", review.left_out_rows);
    assert_eq!(named[0].kind, LeftOutKind::Book);
    assert_eq!(
        named[0].reason,
        ryn_text::text!("core-sync-highlights-left-out")
    );
}

#[test]
fn a_damaged_krds_file_deletes_no_highlight_of_the_library() {
    let env = Env::new();
    let lib = env.imported();
    let book = dune("documents/Dune - Frank Herbert.azw3");
    let mount = kindle(&env);
    let sdr = mount.join("documents/Dune - Frank Herbert.sdr");
    fs::create_dir_all(&sdr).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.16.2").unwrap();
    fs::write(mount.join(&book.path), kindle_mobi(&book.spec, book.uid)).unwrap();
    let highlight = |chapter| {
        let (start, end, _) = range(&book, chapter);
        KrdsHighlight {
            start,
            end,
            time: 1_791_201_600_000,
            color: None,
        }
    };
    let file = sdr.join("Dune - Frank Herbert.azw3r");
    let data = krds_annotations(&[highlight(0), highlight(1)]);
    fs::write(&file, &data).unwrap();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);

    fs::write(&file, &data[..data.len() - 1]).unwrap();
    a_sync_keeps_the_highlights(&env, &lib, false);

    // Once the file reads again, a highlight that is gone from it is a deleted one.
    fs::write(&file, krds_annotations(&[highlight(0)])).unwrap();
    let review = preview(&env, &lib);
    assert_eq!(review.rows.len(), 1, "{:?}", review.rows);
    assert!(matches!(
        review.rows[0].item,
        SyncItem::TargetOnlyHighlight { .. }
    ));
}

/// An `.mbp` file that ends early gives the records before its end. A highlight or a note
/// after the end is not one that the Kindle deleted.
#[test]
fn an_mbp_file_that_ends_early_deletes_no_highlight_and_no_note_of_the_library() {
    for merge in [false, true] {
        let env = Env::new();
        let lib = env.imported();
        let mut book = dune("documents/Dune - Frank Herbert.mobi");
        let (first, first_end, first_text) = range(&book, 0);
        let (second, second_end, second_text) = range(&book, 1);
        let entries = [
            MbpEntry::Highlight {
                start: first,
                end: first_end,
                text: first_text,
            },
            MbpEntry::Highlight {
                start: second,
                end: second_end,
                text: second_text,
            },
            MbpEntry::Note {
                start: second,
                end: second_end,
                text: "Dry.".into(),
            },
        ];
        let data = kindle_mbp("Dune", book.uid, 0, 1_790_000_000, &entries);
        book.mbp = Some(data.clone());
        write_kindle(&kindle(&env), &[book]);
        env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
        assert!(
            highlights(&env, &lib)
                .iter()
                .any(|a| a.note.as_deref() == Some("Dry."))
        );

        // The end of the file is in the middle of the text of the note.
        let note: Vec<u8> = "Dry."
            .encode_utf16()
            .flat_map(|unit| unit.to_be_bytes())
            .collect();
        let at = data.windows(note.len()).position(|w| w == note).unwrap();
        fs::write(
            kindle(&env).join("documents/Dune - Frank Herbert.mbp"),
            &data[..at + 2],
        )
        .unwrap();
        a_sync_keeps_the_highlights(&env, &lib, merge);
    }
}
