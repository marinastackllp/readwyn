#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice};
use ryn_api::{BookId, DeviceFeature, DeviceKind, SyncDirection, SyncItem};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "Books/Frank Herbert - Dune.epub";

fn tolino_with(env: &Env, firmware: Option<&str>) -> PathBuf {
    let mount = env.paths.mount_roots[0].join("tolino");
    fs::create_dir_all(mount.join(".tolino/cover_images")).unwrap();
    if let Some(version) = firmware {
        fs::create_dir_all(mount.join(".adobe-digital-editions")).unwrap();
        fs::write(
            mount.join(".adobe-digital-editions/device.xml"),
            format!(
                "<?xml version=\"1.0\"?>\n<adept:deviceInfo xmlns:adept=\"http://ns.adobe.com/adept\">\
                 <adept:deviceClass>tolino</adept:deviceClass><adept:deviceName>tolino</adept:deviceName>\
                 <adept:version name=\"tolino\" value=\"{version}\"/></adept:deviceInfo>\n"
            ),
        )
        .unwrap();
    }
    mount
}

fn without_shelves(env: &Env, lib: &ryn_api::LibraryId) {
    for old in env.core.book(lib, DUNE).unwrap().row.shelves {
        env.core.set_shelf(lib, DUNE, &old, false).unwrap();
    }
}

fn tolino(env: &Env) -> PathBuf {
    tolino_with(env, Some("16.2.2"))
}

fn entry(title: &str, facts: &str, marked: &str, minute: u32) -> String {
    format!(
        "{title}\n{facts}\n\"{marked}\"\nAdded on\u{a0}09/28/2026 | 13:{minute:02}\n\n-----------------------------------\n\n"
    )
}

fn red_rising(
    env: &Env,
    lib: &ryn_api::LibraryId,
    mount: &Path,
    chapters: Vec<Vec<String>>,
) -> BookId {
    let mut spec = ryn_fixtures::books::BookSpec::new("Red Rising", "Pierce Brown");
    spec.chapters = chapters;
    let bytes = ryn_fixtures::books::epub(&spec);
    let file = env.file("Red Rising - Pierce Brown.epub", &bytes);
    let book = env.core.add_books(lib, &[file]).unwrap().added[0];
    fs::create_dir_all(mount.join("Books")).unwrap();
    fs::write(mount.join("Books/Red Rising.epub"), bytes).unwrap();
    book
}

fn added_texts(preview: &ryn_api::SyncPreview) -> Vec<&str> {
    preview
        .rows
        .iter()
        .filter_map(|r| match &r.item {
            SyncItem::AddHighlight { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn an_android_tolino_is_an_e_reader_with_its_own_key() {
    let env = Env::new();
    let lib = env.imported();
    let mount = tolino(&env);
    let device = env.core.detect_device().unwrap().unwrap();
    assert_eq!(device.kind, DeviceKind::AndroidTolino);
    assert_eq!(device.mount_point, mount);
    assert_eq!(device.firmware.as_deref(), Some("16.2.2"));
    assert_eq!(device.key, None);
    let lacks: Vec<DeviceFeature> = device.unavailable.iter().map(|u| u.feature).collect();
    for feature in [
        DeviceFeature::Progress,
        DeviceFeature::Status,
        DeviceFeature::Rating,
        DeviceFeature::TimeSpent,
        DeviceFeature::HighlightColors,
        DeviceFeature::HighlightDeletions,
        DeviceFeature::HighlightsToDevice,
        DeviceFeature::MyWords,
        DeviceFeature::Collections,
    ] {
        assert!(lacks.contains(&feature), "{feature:?}");
    }
    assert!(!lacks.contains(&DeviceFeature::Firmware));

    env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert!(mount.join(".readwyn/device-id").is_file());
    let device = env.core.detect_device().unwrap().unwrap();
    assert!(
        device
            .key
            .as_deref()
            .is_some_and(|k| k.starts_with("tolino:")),
        "{device:?}"
    );
    assert_eq!(device.book_count, Some(1));
    let to_device = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::ToDevice)
        .unwrap();
    assert!(to_device.rows.is_empty(), "{:?}", to_device.rows);

    let ejected = Arc::new(Mutex::new(Vec::new()));
    let seen = ejected.clone();
    env.core.set_ejector(Box::new(move |mount| {
        seen.lock().unwrap().push(mount.to_owned());
        Ok(())
    }));
    env.core.eject_device(&mount).unwrap();
    assert_eq!(*ejected.lock().unwrap(), std::slice::from_ref(&mount));
}

#[test]
fn a_book_goes_into_books_and_a_second_send_writes_nothing() {
    let env = Env::new();
    let lib = env.imported();
    without_shelves(&env, &lib);
    let mount = tolino(&env);
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    let sent = mount.join(DUNE_PATH);
    let meta = ryn_formats::read_metadata(&sent, ryn_api::Format::Epub).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Dune"));
    let again = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(again.already_on_device, [DUNE], "{again:?}");
    let files = env.core.device_files(&lib, DUNE).unwrap();
    assert_eq!(files[0].path, DUNE_PATH);
    let contents = env.core.device_books(&lib).unwrap();
    assert_eq!(contents.in_library, [DUNE], "{contents:?}");
}

#[test]
fn a_book_of_a_shelf_goes_into_the_folder_of_the_shelf() {
    let env = Env::new();
    let lib = env.imported();
    without_shelves(&env, &lib);
    env.core.set_shelf(&lib, DUNE, "Sci-Fi", true).unwrap();
    let mount = tolino(&env);
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    assert!(
        mount
            .join("Books/Sci-Fi/Frank Herbert - Dune.epub")
            .is_file()
    );

    let env = Env::new();
    let lib = env.imported();
    env.core.set_shelf(&lib, DUNE, "Sci-Fi", true).unwrap();
    let mount = tolino_with(&env, None);
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    assert!(mount.join(DUNE_PATH).is_file());
    let device = env.core.detect_device().unwrap().unwrap();
    assert!(
        device
            .unavailable
            .iter()
            .any(|u| u.feature == DeviceFeature::Firmware)
    );
}

#[test]
fn a_removal_deletes_the_book_file() {
    let env = Env::new();
    let lib = env.imported();
    without_shelves(&env, &lib);
    let mount = tolino(&env);
    env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert!(mount.join(DUNE_PATH).is_file());
    env.core.remove_from_device(&lib, DUNE, &mount).unwrap();
    assert!(!mount.join(DUNE_PATH).exists());
    assert_eq!(env.core.device_files(&lib, DUNE).unwrap(), []);
}

#[test]
fn highlights_and_notes_come_from_notes_txt_once() {
    let env = Env::new();
    let lib = env.imported();
    let mount = tolino(&env);
    let book = red_rising(
        &env,
        &lib,
        &mount,
        vec![
            vec![
                "I live for the dream that my children will be born free.".into(),
                "Break the chains.".into(),
            ],
            vec![
                "Man cannot be free if he does not know that he is a slave.".into(),
                "Hope is a dangerous thing.".into(),
            ],
        ],
    );
    let title = "Red Rising (Brown, Pierce)";
    let notes = [
        entry(title, "Highlight\u{a0}on page\u{a0}12: ", "Break the chains.", 1),
        format!(
            "{title}\nNotiz\u{a0}auf Seite\u{a0}30-31: Hope.\n\"Hope is a  dangerous\nthing.\"\nHinzugefügt am\u{a0}28.09.2026 | 13:02\n\n-----------------------------------\n\n"
        ),
        format!(
            "{title}\nBookmark\u{a0}on page\u{a0}40: \"Page\"\nAdded on\u{a0}09/28/2026 | 13:03\n\n-----------------------------------\n\n"
        ),
    ]
    .concat();
    fs::write(mount.join("notes.txt"), &notes).unwrap();

    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(
        added_texts(&preview),
        ["Break the chains.", "Hope is a dangerous thing."],
        "{:?}",
        preview.rows
    );
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.annotations.len(), 2, "{:?}", detail.annotations);
    for annotation in &detail.annotations {
        assert_eq!(annotation.source, "tolino");
        assert!(annotation.anchor.is_some(), "an anchor: {annotation:?}");
    }
    let noted = detail
        .annotations
        .iter()
        .find(|a| a.text.starts_with("Hope"))
        .unwrap();
    assert_eq!(noted.note.as_deref(), Some("Hope."));

    let again = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert!(again.rows.is_empty(), "{:?}", again.rows);
    assert_eq!(fs::read_to_string(mount.join("notes.txt")).unwrap(), notes);
}

#[test]
fn a_highlight_of_a_book_without_an_author_goes_to_the_title_with_its_brackets() {
    for with_faust in [false, true] {
        let env = Env::new();
        let lib = env.imported();
        let mount = tolino(&env);
        fs::create_dir_all(mount.join("Books")).unwrap();
        let add = |title: &str| {
            let mut spec = ryn_fixtures::books::BookSpec::new(title, "");
            spec.authors.clear();
            spec.chapters = vec![vec!["Es irrt der Mensch, solang er strebt.".into()]];
            let bytes = ryn_fixtures::books::epub(&spec);
            fs::write(mount.join(format!("Books/Unknown - {title}.epub")), &bytes).unwrap();
            let file = env.file(&format!("{title}.epub"), &bytes);
            env.core.add_books(&lib, &[file]).unwrap().added[0]
        };
        let part = add("Faust (Erster Teil)");
        if with_faust {
            add("Faust");
        }
        let notes = entry(
            "Faust (Erster Teil)",
            "Highlight\u{a0}on page\u{a0}12: ",
            "Es irrt der Mensch, solang er strebt.",
            1,
        );
        fs::write(mount.join("notes.txt"), notes).unwrap();
        let preview = env
            .core
            .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
            .unwrap();
        let books: Vec<BookId> = preview
            .rows
            .iter()
            .filter(|r| matches!(r.item, SyncItem::AddHighlight { .. }))
            .map(|r| r.book)
            .collect();
        assert_eq!(
            books,
            [part],
            "with Faust: {with_faust}: {:?}",
            preview.rows
        );
    }
}

#[test]
fn an_entry_of_an_unknown_form_stays_out_and_the_review_counts_it() {
    let env = Env::new();
    let lib = env.imported();
    let mount = tolino(&env);
    red_rising(&env, &lib, &mount, vec![vec!["Break the chains.".into()]]);
    let title = "Red Rising (Brown, Pierce)";
    let notes = [
        entry(
            title,
            "Subrayado\u{a0}en la página\u{a0}12: ",
            "Break the chains.",
            1,
        ),
        entry(
            title,
            "Highlight\u{a0}on page\u{a0}12: ",
            "Break the chains.",
            2,
        ),
    ]
    .concat();
    fs::write(mount.join("notes.txt"), notes).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(added_texts(&preview), ["Break the chains."]);
    assert!(
        preview.notes.iter().any(|n| n
            == "1 entry of notes.txt has a form that Readwyn does not know, so this sync leaves it out."),
        "{:?}",
        preview.notes
    );
}

#[test]
fn a_highlight_whose_text_is_in_the_book_twice_comes_without_a_place() {
    let env = Env::new();
    let lib = env.imported();
    let mount = tolino(&env);
    let book = red_rising(
        &env,
        &lib,
        &mount,
        vec![
            vec!["Break the chains.".into(), "Then rise.".into()],
            vec!["Break the chains.".into(), "Then fall.".into()],
        ],
    );
    let notes = entry(
        "Red Rising (Brown, Pierce)",
        "Highlight\u{a0}on page\u{a0}12: ",
        "Break the chains.",
        1,
    );
    fs::write(mount.join("notes.txt"), notes).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(added_texts(&preview), ["Break the chains."]);
    assert!(
        preview.notes.iter().any(|n| n
            == "The marked text of 1 highlight is not in the book once, so the highlight comes in without a place in the book."),
        "{:?}",
        preview.notes
    );
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.annotations.len(), 1, "{:?}", detail.annotations);
    assert_eq!(detail.annotations[0].anchor, None);
}

/// `notes.txt` keeps the entries of a removed book, and of a book of the shop, whose file is
/// in no searched folder. Such a title can start with the title of a book on the device, or
/// be the same title by another author.
#[test]
fn the_highlights_of_a_book_that_is_no_file_on_the_tolino_go_to_no_other_book() {
    let env = Env::new();
    let lib = env.imported();
    without_shelves(&env, &lib);
    let mount = tolino(&env);
    env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert!(mount.join(DUNE_PATH).is_file());
    let facts = "Highlight\u{a0}on page\u{a0}12: ";
    let notes = [
        entry("Dune (Herbert, Frank)", facts, "Of the book itself.", 1),
        entry("Dune Messiah (Herbert, Frank)", facts, "Of a sequel.", 2),
        entry("Dune: Tales (Else, Somebody)", facts, "Of other tales.", 3),
        entry("Dune (Else, Somebody)", facts, "Of another Dune.", 4),
    ];
    fs::write(mount.join("notes.txt"), notes.concat()).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(added_texts(&preview), ["Of the book itself."]);
    let note = ryn_text::text!("core-sync-tolino-no-book", count = 3);
    assert!(preview.notes.contains(&note), "{:?}", preview.notes);
}

/// A send writes into `Books/` and leaves the file of the same book in `Downloads/`.
#[test]
fn the_highlights_of_a_book_with_two_files_on_the_tolino_come_into_the_library() {
    let env = Env::new();
    let lib = env.imported();
    let mount = tolino(&env);
    let book = red_rising(&env, &lib, &mount, vec![vec!["Break the chains.".into()]]);
    let download = mount.join("Downloads/Red Rising.epub");
    fs::create_dir_all(mount.join("Downloads")).unwrap();
    fs::rename(mount.join("Books/Red Rising.epub"), &download).unwrap();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    env.core.send_to_device(&lib, &[book]).unwrap();
    assert!(download.is_file());
    assert!(mount.join("Books/Pierce Brown - Red Rising.epub").is_file());
    let notes = entry(
        "Red Rising (Brown, Pierce)",
        "Highlight\u{a0}on page\u{a0}12: ",
        "Break the chains.",
        1,
    );
    fs::write(mount.join("notes.txt"), notes).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(added_texts(&preview), ["Break the chains."]);
    assert!(
        preview.left_out_rows.is_empty(),
        "{:?}",
        preview.left_out_rows
    );
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.annotations.len(), 1, "{:?}", detail.annotations);
}

/// Two books of the library with one title, one with the highlighted text, both sent to the
/// Tolino: an entry of `notes.txt` can be of either.
#[test]
fn a_highlight_of_one_of_two_sent_books_of_one_title_goes_to_neither_and_the_review_names_both() {
    for author in ["Pierce Brown", ""] {
        let env = Env::new();
        let lib = env.imported();
        let mount = tolino(&env);
        let books = ["Break the chains.", "Then rise."].map(|text| {
            let mut spec = ryn_fixtures::books::BookSpec::new("Skript", author);
            spec.chapters = vec![vec![text.into()]];
            let file = env.file(&format!("{text}epub"), &ryn_fixtures::books::epub(&spec));
            let report = env.core.add_books(&lib, &[file]).unwrap();
            let choices: Vec<AddChoice> = report
                .review
                .iter()
                .map(|review| AddChoice {
                    path: review.path.clone(),
                    action: AddAction::NewBook,
                })
                .collect();
            let reviewed = env.core.add_reviewed(&lib, &choices).unwrap();
            *report.added.iter().chain(&reviewed.added).next().unwrap()
        });
        let sent = env.core.send_to_device(&lib, &books).unwrap();
        assert_eq!(sent.copied, books, "{sent:?}");
        let title = if author.is_empty() {
            "Skript"
        } else {
            "Skript (Brown, Pierce)"
        };
        let facts = "Highlight\u{a0}on page\u{a0}12: ";
        fs::write(
            mount.join("notes.txt"),
            entry(title, facts, "Break the chains.", 1),
        )
        .unwrap();
        let preview = env
            .core
            .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
            .unwrap();
        assert_eq!(added_texts(&preview), [""; 0], "{author:?}");
        let mut named: Vec<BookId> = preview
            .left_out_rows
            .iter()
            .filter_map(|row| row.book)
            .collect();
        named.sort_unstable();
        assert_eq!(named, books, "{author:?}");
    }
}
