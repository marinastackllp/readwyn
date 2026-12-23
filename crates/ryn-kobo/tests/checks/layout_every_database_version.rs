//! Each read and each write of the Kobo code against every database layout that Readwyn
//! knows (`ryn_kobo::layout`): the database version of each known firmware from 3.19 (126)
//! to 6.0 (222), and the layouts of the upgrade paths that differ (firmware 3.19 and 3.4.1,
//! and the coded names of firmware 5.18). A write to a layout that Readwyn does not know
//! changes nothing and names the reason.

use std::fs;
use std::path::Path;

use rusqlite::Connection;
use ryn_api::{AnnotationKind, HighlightColor, Timestamp};
use ryn_device::Membership;
use ryn_fixtures::kobo::{
    FIRMWARE_DATABASE_VERSIONS, KoboBook, KoboHighlight, KoboLayout, write_device_at,
};
use ryn_kobo::KoboDevice;
use ryn_kobo::write::{
    BookChange, BookmarkChange, DeviceWrite, NewBookmark, NewWord, NoteChange, WordChange,
};

const BOOK: &str = "file:///mnt/onboard/Books/A - B.kepub.epub";

/// Every layout to check: the version of each known firmware, and the path variants.
fn layouts() -> Vec<KoboLayout> {
    let mut out: Vec<KoboLayout> = FIRMWARE_DATABASE_VERSIONS
        .iter()
        .map(|v| KoboLayout::new(*v))
        .collect();
    for version in [126, 129, 149, 163, 176] {
        let mut from_3_19 = KoboLayout::new(version);
        from_3_19.upgraded_from_3_19 = true;
        out.push(from_3_19);
        let mut by_3_4_1 = KoboLayout::new(version);
        by_3_4_1.upgraded_by_3_4_1 = true;
        out.push(by_3_4_1);
    }
    // A database that firmware 6.0 left at version 220 has the plain names.
    let mut plain = KoboLayout::new(220);
    plain.coded_names = false;
    out.push(plain);
    out
}

fn device_at(layout: &KoboLayout) -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.read_status = 1;
    book.percent_read = 37;
    book.date_last_read = Some("2026-10-05T08:00:00.250".into());
    book.time_spent_reading = 5400;
    book.rest_of_book_estimate = 600;
    book.rating = Some((4, "2026-10-05T08:00:00Z".into()));
    book.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
    let mut highlight = KoboHighlight::new("kobo-1", "OEBPS/ch1.xhtml", "Made on the Kobo.", None);
    highlight.color = 2;
    let note = KoboHighlight::new(
        "kobo-2",
        "OEBPS/ch1.xhtml",
        "A noted line.",
        Some("A note."),
    );
    book.highlights = vec![highlight, note];
    book.words = vec![("Perfunctory".into(), "2026-01-09T20:47:22Z".into())];
    book.collections = vec!["Favourites".into()];
    write_device_at(&root.path().join("KOBOeReader"), &[book], layout);
    let device = ryn_kobo::detect(root.path()).remove(0);
    // A database of firmware 4.0 and later is in WAL mode.
    database(&device)
        .query_row("PRAGMA journal_mode = WAL", [], |r| r.get::<_, String>(0))
        .unwrap();
    (root, device)
}

fn database(device: &KoboDevice) -> Connection {
    Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap()
}

/// The colour that the read gives: none without the `Color` column (database versions
/// before 175), so that the library keeps its own.
fn colour(layout: &KoboLayout, colour: HighlightColor) -> Option<HighlightColor> {
    layout.has_column("Bookmark", "Color").then_some(colour)
}

fn reads(layout: &KoboLayout, device: &KoboDevice) {
    let name = format!("{layout:?}");
    let books = device.read_books().expect(&name);
    assert_eq!(books.len(), 1, "{name}");
    let book = &books[0];
    assert_eq!(book.read_status, 1, "{name}");
    assert_eq!(book.percent_read, Some(37.0), "{name}");
    assert_eq!(
        book.last_read,
        Timestamp::parse_rfc3339("2026-10-05T08:00:00.250Z"),
        "{name}"
    );
    let spent = layout
        .has_column("content", "TimeSpentReading")
        .then_some(5400);
    assert_eq!(book.time_spent_seconds, spent, "{name}");
    assert_eq!(book.rest_estimate_seconds, Some(600), "{name}");
    assert_eq!(
        book.rating,
        Some((8, Timestamp::parse_rfc3339("2026-10-05T08:00:00Z"))),
        "{name}"
    );
    assert!(device.list_books().expect(&name)[0].in_database, "{name}");

    let mut annotations = device.read_annotations().expect(&name);
    annotations.sort_by(|a, b| a.id.cmp(&b.id));
    let kinds: Vec<(&str, AnnotationKind, Option<HighlightColor>)> = annotations
        .iter()
        .map(|a| (a.id.as_str(), a.kind, a.color))
        .collect();
    assert_eq!(
        kinds,
        [
            (
                "kobo-1",
                AnnotationKind::Highlight,
                colour(layout, HighlightColor::Blue)
            ),
            (
                "kobo-2",
                AnnotationKind::Note,
                colour(layout, HighlightColor::Yellow)
            ),
        ],
        "{name}"
    );
    assert_eq!(annotations[1].note.as_deref(), Some("A note."), "{name}");

    let words = device.read_words().expect(&name);
    if layout.has_table("WordList") {
        let words = words.expect(&name);
        assert_eq!(words.len(), 1, "{name}");
        assert_eq!(words[0].text, "Perfunctory", "{name}");
        let created = layout
            .has_column("WordList", "DateCreated")
            .then(|| Timestamp::parse_rfc3339("2026-01-09T20:47:22Z").unwrap());
        assert_eq!(words[0].created, created, "{name}");
    } else {
        assert_eq!(words, None, "{name}");
    }

    assert_eq!(
        device.read_collections().expect(&name),
        Some(vec![Membership {
            collection: "Favourites".into(),
            content_id: BOOK.into(),
        }]),
        "{name}"
    );
}

fn writes(layout: &KoboLayout, device: &KoboDevice, backups: &Path) {
    let name = format!("{layout:?}");
    let words = layout.has_table("WordList");
    let at = Timestamp::parse_rfc3339("2026-11-01T10:00:00.500Z").unwrap();
    let write = DeviceWrite {
        inserts: vec![NewBookmark {
            id: "mac-1".into(),
            volume_id: BOOK.into(),
            content_id: device
                .chapter_content_id(BOOK, "OEBPS/ch1.xhtml")
                .expect(&name)
                .expect(&name),
            start: ("span#kobo\\.2\\.1".into(), 0),
            end: ("span#kobo\\.2\\.1".into(), 9),
            text: "Fear is t".into(),
            note: Some("A note from the Mac.".into()),
            chapter_progress: 0.25,
            created: Timestamp(1_790_000_000_123),
            modified: Timestamp(1_790_000_050_000),
            color: HighlightColor::Green,
        }],
        updates: vec![BookmarkChange {
            id: "kobo-1".into(),
            note: NoteChange::Set(Some("Now a note.".into())),
            color: HighlightColor::Pink,
            modified: Some(Timestamp(1_790_000_150_000)),
        }],
        deletes: vec!["kobo-2".into()],
        books: vec![BookChange {
            content_id: BOOK.into(),
            read_status: Some(2),
            progress: Some((100, Some(at))),
            rating: Some(5),
            time_spent_seconds: Some(7200),
        }],
        word_inserts: if words {
            vec![NewWord {
                text: "Laconic".into(),
                volume_id: BOOK.into(),
                dict_suffix: "-en".into(),
                created: Timestamp(1_790_000_000_000),
            }]
        } else {
            Vec::new()
        },
        word_updates: if words {
            vec![WordChange {
                text: "Perfunctory".into(),
                volume_id: BOOK.into(),
                created: Timestamp(1_790_000_100_000),
            }]
        } else {
            Vec::new()
        },
        word_deletes: Vec::new(),
        collection_adds: vec![Membership {
            collection: "Classics".into(),
            content_id: BOOK.into(),
        }],
        collection_removes: vec![Membership {
            collection: "Favourites".into(),
            content_id: BOOK.into(),
        }],
        details: Vec::new(),
    };
    device
        .write_annotations(&write, backups, Timestamp(1_790_000_200_000))
        .expect(&name);

    let mut annotations = device.read_annotations().expect(&name);
    annotations.sort_by(|a, b| a.id.cmp(&b.id));
    let kinds: Vec<(&str, AnnotationKind, Option<HighlightColor>)> = annotations
        .iter()
        .map(|a| (a.id.as_str(), a.kind, a.color))
        .collect();
    assert_eq!(
        kinds,
        [
            (
                "kobo-1",
                AnnotationKind::Note,
                colour(layout, HighlightColor::Pink)
            ),
            (
                "mac-1",
                AnnotationKind::Note,
                colour(layout, HighlightColor::Green)
            ),
        ],
        "{name}"
    );
    let book = device.read_books().expect(&name).remove(0);
    assert_eq!(book.read_status, 2, "{name}");
    assert_eq!(book.percent_read, Some(100.0), "{name}");
    assert_eq!(book.last_read, Some(at), "{name}");
    assert_eq!(book.rating.map(|r| r.0), Some(10), "{name}");
    let spent = layout
        .has_column("content", "TimeSpentReading")
        .then_some(7200);
    assert_eq!(book.time_spent_seconds, spent, "{name}");
    if words {
        let mut found: Vec<String> = device
            .read_words()
            .expect(&name)
            .expect(&name)
            .into_iter()
            .map(|w| w.text)
            .collect();
        found.sort();
        assert_eq!(found, ["Laconic", "Perfunctory"], "{name}");
        let delete = DeviceWrite {
            word_deletes: vec!["Laconic".into()],
            ..DeviceWrite::default()
        };
        device
            .write_annotations(&delete, backups, Timestamp(1_790_000_300_000))
            .expect(&name);
        assert_eq!(device.read_words().expect(&name).expect(&name).len(), 1);
    }
    assert_eq!(
        device.read_collections().expect(&name),
        Some(vec![Membership {
            collection: "Classics".into(),
            content_id: BOOK.into(),
        }]),
        "{name}"
    );
    let conn = database(device);
    let check: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .unwrap();
    assert_eq!(check, "ok", "{name}");
    drop(conn);
    let sqlite = device.mount.join(".kobo/KoboReader.sqlite");
    assert!(!sqlite.with_extension("sqlite-wal").exists(), "{name}");
}

#[test]
fn every_read_and_write_works_at_every_database_layout() {
    for layout in layouts() {
        let (root, device) = device_at(&layout);
        reads(&layout, &device);
        writes(&layout, &device, &root.path().join("backups"));
    }
}

/// A write to a layout that Readwyn does not know: the error names the reason, and the
/// write makes no backup and changes no byte of the database.
fn refused(device: &KoboDevice, root: &Path) -> String {
    let sqlite = device.mount.join(".kobo/KoboReader.sqlite");
    let before = fs::read(&sqlite).unwrap();
    let backups = root.join("backups");
    let write = DeviceWrite {
        deletes: vec!["kobo-1".into()],
        books: vec![BookChange {
            content_id: BOOK.into(),
            read_status: Some(2),
            ..BookChange::default()
        }],
        ..DeviceWrite::default()
    };
    let error = device
        .write_annotations(&write, &backups, Timestamp(1_790_000_200_000))
        .expect_err("a write to an unknown layout fails")
        .to_string();
    assert!(!backups.exists(), "{error}");
    assert_eq!(fs::read(&sqlite).unwrap(), before, "{error}");
    error
}

fn plain_device_at(version: u32) -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.highlights = vec![KoboHighlight::new("kobo-1", "ch1.xhtml", "Text.", None)];
    write_device_at(
        &root.path().join("KOBOeReader"),
        &[book],
        &KoboLayout::new(version),
    );
    let device = ryn_kobo::detect(root.path()).remove(0);
    (root, device)
}

#[test]
fn a_database_older_than_firmware_3_19_is_not_written() {
    let (root, device) = plain_device_at(124);
    let error = refused(&device, root.path());
    assert!(error.contains("older than 3.19"), "{error}");
    assert!(error.contains("124"), "{error}");
    // The read still works.
    assert_eq!(device.read_annotations().unwrap().len(), 1);
}

#[test]
fn a_database_newer_than_firmware_6_0_is_not_written() {
    let (root, device) = plain_device_at(176);
    database(&device)
        .execute("UPDATE DbVersion SET version = 223", [])
        .unwrap();
    let error = refused(&device, root.path());
    assert!(error.contains("does not know the database"), "{error}");
    assert!(error.contains("223"), "{error}");
}

#[test]
fn a_database_without_a_version_is_not_written() {
    let (root, device) = plain_device_at(176);
    database(&device)
        .execute("DELETE FROM DbVersion", [])
        .unwrap();
    let error = refused(&device, root.path());
    assert!(error.contains("no database version"), "{error}");
}

#[test]
fn a_column_more_or_less_than_the_layout_stops_the_write() {
    let changes = [
        "ALTER TABLE Bookmark ADD COLUMN Extra TEXT",
        "ALTER TABLE Bookmark DROP COLUMN ContextString",
        "ALTER TABLE Bookmark DROP COLUMN Color",
    ];
    for change in changes {
        let (root, device) = plain_device_at(176);
        database(&device).execute_batch(change).unwrap();
        let error = refused(&device, root.path());
        assert!(error.contains("table Bookmark"), "{change}: {error}");
        assert!(error.contains("176"), "{change}: {error}");
    }
    // Only a part of the columns of the step 126 of firmware 4.0: no known path.
    let (root, device) = plain_device_at(160);
    database(&device)
        .execute_batch("ALTER TABLE content DROP COLUMN TimeSpentReading")
        .unwrap();
    let error = refused(&device, root.path());
    assert!(error.contains("table content"), "{error}");
    // A table that the version does not have yet.
    let (root, device) = plain_device_at(131);
    database(&device)
        .execute_batch("CREATE TABLE WordList (Text TEXT, VolumeId TEXT, DictSuffix TEXT)")
        .unwrap();
    let error = refused(&device, root.path());
    assert!(error.contains("table WordList"), "{error}");
}
