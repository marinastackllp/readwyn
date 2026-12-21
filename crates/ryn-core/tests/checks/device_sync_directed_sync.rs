#[path = "../support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{
    BookId, LeftOutKind, LibraryId, ReadingStatus, SyncChoices, SyncDirection, SyncField, SyncItem,
    SyncPreview, SyncReport,
};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, write_calibre_device_files, write_device};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";

fn dune_entry() -> CalibreDeviceEntry {
    CalibreDeviceEntry {
        lpath: DUNE_PATH.into(),
        uuid: Some("00000000-0000-4000-8000-000000000001".into()),
        application_id: Some(1),
        title: "Dune".into(),
        authors: vec![],
    }
}

/// A Kobo at `env.kobo()` with `books`, and calibre's device list that maps Dune.
fn kobo_with(env: &Env, books: &[KoboBook]) {
    write_device(&env.kobo(), books);
    write_calibre_device_files(&env.kobo(), "main", &[dune_entry()]);
}

fn kobo_db(env: &Env) -> rusqlite::Connection {
    rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap()
}

fn apply(env: &Env, lib: &LibraryId, preview: &SyncPreview, merge: bool) -> SyncReport {
    env.core
        .apply_device_sync(
            lib,
            preview.id,
            &SyncChoices {
                merge,
                unchecked: Vec::new(),
            },
        )
        .unwrap()
}

fn only_shelf(env: &Env, lib: &LibraryId, shelf: &str) {
    for old in env.core.book(lib, DUNE).unwrap().row.shelves {
        env.core.set_shelf(lib, DUNE, &old, false).unwrap();
    }
    env.core.set_shelf(lib, DUNE, shelf, true).unwrap();
}

fn left_out_books(preview: &SyncPreview) -> Vec<String> {
    let mut titles: Vec<String> = preview
        .left_out_rows
        .iter()
        .filter(|r| r.kind == LeftOutKind::Book)
        .map(|r| r.book_title.clone())
        .collect();
    titles.sort();
    titles
}

fn kindle_mount(env: &Env) -> PathBuf {
    env.paths.mount_roots[0].join("Kindle")
}

fn preview_at(env: &Env, lib: &LibraryId, mount: &Path, direction: SyncDirection) -> SyncPreview {
    env.core.preview_device_sync(lib, mount, direction).unwrap()
}

#[test]
fn mut_device_values_of_two_books_each_reach_their_book() {
    let env = Env::new();
    let lib = env.imported();
    // Both books are unopened on the Kobo. The library has Dune as read (with progress,
    // rating, and time) and Emma as currently reading.
    let dune = KoboBook::new(
        "Frank Herbert/Dune - Frank Herbert.epub",
        "Dune",
        "Frank Herbert",
    );
    let emma = KoboBook::new("Books/emma.epub", "Emma", "Jane Austen");
    write_device(&env.kobo(), &[dune, emma]);
    env.core
        .set_status(&lib, DUNE, Some(ReadingStatus::Read))
        .unwrap();
    env.core
        .set_status(&lib, BookId(3), Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let status_books: Vec<BookId> = preview
        .rows
        .iter()
        .filter(|r| {
            matches!(
                r.item,
                SyncItem::Field {
                    field: SyncField::Status,
                    ..
                }
            )
        })
        .map(|r| r.book)
        .collect();
    assert_eq!(status_books, [DUNE, BookId(3)], "{:?}", preview.rows);
    apply(&env, &lib, &preview, true);
    let status_of = |path: &str| -> i64 {
        kobo_db(&env)
            .query_row(
                "SELECT ReadStatus FROM content WHERE ContentType = 6 AND ContentID = ?1",
                [format!("file:///mnt/onboard/{path}")],
                |r| r.get(0),
            )
            .unwrap()
    };
    assert_eq!(status_of("Frank Herbert/Dune - Frank Herbert.epub"), 2);
    // The second book's status is not lost in the first book's change.
    assert_eq!(status_of("Books/emma.epub"), 1);
}

#[test]
fn mut_a_kobo_that_adds_books_gets_no_id_and_still_syncs_to_the_library() {
    let env = Env::new();
    let lib = env.imported();
    let mut dune = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    dune.read_status = 1;
    dune.percent_read = 40;
    dune.date_last_read = Some("2026-01-01T10:00:00Z".into());
    kobo_with(&env, &[dune]);
    std::fs::write(env.kobo().join("New Book.kepub.epub"), b"not added yet").unwrap();

    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let error = env
        .core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap_err();
    assert!(error.message.contains("still adding"), "{error}");
    assert!(!env.kobo().join(".readwyn/device-id").exists());

    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert!(!preview.rows.is_empty());
    let report = env
        .core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    assert!(report.values_set > 0, "{report:?}");
    assert_eq!(
        env.core.book(&lib, DUNE).unwrap().row.percent_read,
        Some(40.0)
    );
}

#[test]
fn mut_an_earlier_app_word_updates_the_word_on_the_kobo() {
    let env = Env::new();
    let lib = env.imported();
    let mut dune = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    dune.words = vec![("Perfunctory".into(), "2030-01-01T00:00:00Z".into())];
    kobo_with(&env, &[dune]);
    // The app saves the word now, before the device's date.
    env.core.save_word("perfunctory", &lib, DUNE).unwrap();
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let to = preview
        .rows
        .iter()
        .find_map(|r| match &r.item {
            SyncItem::UpdateWord { to, .. } => Some(*to),
            _ => None,
        })
        .unwrap_or_else(|| panic!("an update row: {:?}", preview.rows));
    let report = apply(&env, &lib, &preview, true);
    assert_eq!(report.words_updated, 1);
    let (volume, created): (String, String) = kobo_db(&env)
        .query_row(
            "SELECT VolumeId, DateCreated FROM WordList WHERE Text = 'Perfunctory'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(volume, format!("file:///mnt/onboard/{DUNE_PATH}"));
    assert_eq!(created, ryn_device::modified_text(to));
}

#[test]
fn mut_replacing_counts_the_shelves_added_and_removed_in_both_directions() {
    let env = Env::new();
    let lib = env.imported();
    let mut dune = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    dune.collections = vec!["Sci-fi".into()];
    kobo_with(&env, &[dune]);
    only_shelf(&env, &lib, "Favourites");

    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let report = apply(&env, &lib, &preview, false);
    assert_eq!(
        (report.shelves_added, report.shelves_removed),
        (1, 1),
        "{report:?}"
    );
    assert_eq!(env.core.book(&lib, DUNE).unwrap().row.shelves, ["Sci-fi"]);

    only_shelf(&env, &lib, "Favourites");
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let report = apply(&env, &lib, &preview, false);
    assert_eq!(
        (report.shelves_added, report.shelves_removed),
        (1, 1),
        "{report:?}"
    );
}

#[test]
fn mut_device_to_readwyn_counts_each_reading_value_once() {
    let env = Env::new();
    let lib = env.imported();
    let mut dune = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    dune.read_status = 1;
    dune.percent_read = 40;
    dune.date_last_read = Some("2026-01-01T10:00:00Z".into());
    dune.time_spent_reading = 4321;
    dune.rating = Some((2, "2026-01-01T10:00:00Z".into()));
    kobo_with(&env, &[dune]);
    env.core
        .set_status(&lib, DUNE, Some(ReadingStatus::Read))
        .unwrap();
    env.core.record_progress(&lib, DUNE, 100.0).unwrap();
    env.core.set_rating(&lib, DUNE, Some(10)).unwrap();

    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let fields: Vec<SyncField> = preview
        .rows
        .iter()
        .filter_map(|r| match &r.item {
            SyncItem::Field { field, .. } => Some(*field),
            _ => None,
        })
        .collect();
    for field in [
        SyncField::Status,
        SyncField::Progress,
        SyncField::Rating,
        SyncField::TimeSpent,
    ] {
        assert!(fields.contains(&field), "{field:?}: {:?}", preview.rows);
    }
    let report = apply(&env, &lib, &preview, true);
    assert_eq!(report.values_set, fields.len() as u32, "{report:?}");
    assert_eq!(report.values_set, 4, "{report:?}");
}

#[test]
fn mut_a_kobo_book_opened_at_zero_percent_is_left_out_and_an_unopened_one_is_not() {
    let env = Env::new();
    let lib = env.imported();
    // Opened (status 1) at 0 %, and never opened (status 0).
    let mut opened = KoboBook::new("Books/opened.epub", "A Stranger Opened", "Nobody");
    opened.read_status = 1;
    opened.percent_read = 0;
    let untouched = KoboBook::new("Books/untouched.epub", "A Stranger Untouched", "Nobody");
    write_device(&env.kobo(), &[opened, untouched]);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert_eq!(left_out_books(&preview), ["A Stranger Opened"]);
}

#[test]
fn mut_a_kindle_book_read_past_its_start_is_left_out_and_one_at_its_start_is_not() {
    let env = Env::new();
    let lib = env.imported();
    let book = |title: &str, uid: u32, at_start: bool| {
        let mut spec = ryn_fixtures::books::BookSpec::new(title, "Nobody");
        spec.chapters = vec![vec![
            format!("The first paragraph of {title}, with a few words in it."),
            format!("The second paragraph of {title}, with a few more words in it."),
        ]];
        let path = format!("documents/{title} - Nobody.mobi");
        let mut book = ryn_fixtures::kindle::KindleBook::new(&path, spec, uid);
        let last_read = if at_start {
            0
        } else {
            book.html().len() as u32 / 2
        };
        book.mbp = Some(ryn_fixtures::kindle::kindle_mbp(
            title,
            uid,
            last_read,
            1_790_000_000,
            &[],
        ));
        book
    };
    let mount = kindle_mount(&env);
    ryn_fixtures::kindle::write_kindle(
        &mount,
        &[
            book("Opened Elsewhere", 0x0101_0101, false),
            book("Waiting At Start", 0x0202_0202, true),
        ],
    );
    let preview = preview_at(&env, &lib, &mount, SyncDirection::FromDevice);
    assert_eq!(left_out_books(&preview), ["Opened Elsewhere"]);
}

#[test]
fn mut_the_words_of_a_kindle_of_firmware_5_come_from_it() {
    let env = Env::new();
    let lib = env.imported();
    let mount = kindle_mount(&env);
    ryn_fixtures::kindle::write_kindle(&mount, &[]);
    std::fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    let conn = rusqlite::Connection::open(mount.join("system/vocabulary/vocab.db")).unwrap();
    conn.execute_batch(
        "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, stem TEXT, lang TEXT,
             category INTEGER, timestamp INTEGER, profileid TEXT);
         CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
             dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER);
         CREATE TABLE BOOK_INFO (id TEXT PRIMARY KEY, asin TEXT, guid TEXT, lang TEXT,
             title TEXT, authors TEXT);
         INSERT INTO WORDS VALUES ('en:sere', 'sere', 'sere', 'en', 0, 1790000000000, '');
         INSERT INTO LOOKUPS VALUES ('l1', 'en:sere', 'b9', 'd', '', 'z', 1790000000000);",
    )
    .unwrap();
    drop(conn);
    // The Kindle lacks words to the device, not from it.
    let device = env
        .core
        .detect_devices()
        .unwrap()
        .into_iter()
        .find(|d| d.mount_point == mount)
        .unwrap();
    assert!(
        device
            .unavailable
            .iter()
            .any(|u| u.feature == ryn_api::DeviceFeature::MyWordsToDevice)
    );
    let preview = preview_at(&env, &lib, &mount, SyncDirection::FromDevice);
    let words: Vec<&str> = preview.left_out.iter().map(|w| w.word.as_str()).collect();
    assert_eq!(words, ["sere"], "{:?}", preview.left_out);
}
