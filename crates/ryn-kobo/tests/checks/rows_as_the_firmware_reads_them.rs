//! The rules of the device for the rows that Readwyn reads and writes (the private notes
//! `kobo-rows.md`, `kobo-import-and-files.md`, and `tolino.md`). `docs/devices/kobo.md`,
//! "Compatibility with each firmware", names the home of each rule.

use std::fs;

use rusqlite::Connection;
use ryn_api::{AnnotationKind, Timestamp};
use ryn_device::Membership;
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, KoboLayout, write_device, write_device_at};
use ryn_kobo::KoboDevice;
use ryn_kobo::write::{DeviceWrite, NewBookmark};

const BOOK: &str = "file:///mnt/onboard/Books/A - B.kepub.epub";

fn device_with(
    layout: &KoboLayout,
    highlights: Vec<KoboHighlight>,
) -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.chapters = vec![("OEBPS/ch1.xhtml".into(), None)];
    book.highlights = highlights;
    book.collections = vec!["Favourites".into()];
    write_device_at(&root.path().join("KOBOeReader"), &[book], layout);
    let device = ryn_kobo::detect(root.path()).remove(0);
    (root, device)
}

fn database(device: &KoboDevice) -> Connection {
    Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap()
}

fn row(id: &str, text: Option<&str>, note: Option<&str>) -> KoboHighlight {
    let mut row = KoboHighlight::new(id, "OEBPS/ch1.xhtml", "", note);
    row.text = text.map(str::to_owned);
    row.kind = None;
    row
}

/// Firmware before database version 164 has no `Type` column. The device's own rule
/// gives the kind: the same start and end is a dog-ear, the text `###MARKUP###` is a
/// stylus markup (4.28.17623 to 4.28.18220), text without a note is a highlight, and a
/// note is a note.
#[test]
fn a_row_without_a_type_gets_its_kind_by_the_rule_of_the_device() {
    let mut dogear = row("dogear", Some("The first words of the page."), None);
    dogear.start = Some(("kobo.4.1".into(), 3));
    dogear.end = Some(("kobo.4.1".into(), 3));
    let markup = row("markup", Some("###MARKUP###"), None);
    let highlight = row("highlight", Some("A highlighted line."), None);
    let note = row("note", Some("A noted line."), Some("The note."));
    let empty = row("empty", None, None);
    let (_root, device) = device_with(
        &KoboLayout::new(163),
        vec![dogear, markup, highlight, note, empty],
    );
    let mut found: Vec<(String, AnnotationKind)> = device
        .read_annotations()
        .unwrap()
        .into_iter()
        .map(|a| (a.id, a.kind))
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        found,
        [
            ("highlight".to_owned(), AnnotationKind::Highlight),
            ("note".to_owned(), AnnotationKind::Note),
        ]
    );
}

/// The device reads a flag of the type text: `0` and a text that starts with `false` in
/// any case are false, every other text is true. It reads an integer and NULL as false.
#[test]
fn hidden_reads_as_the_device_reads_it() {
    let values: [(&str, &str, bool); 8] = [
        ("text-true", "'true'", true),
        ("text-True", "'True'", true),
        ("text-one", "'1'", false),
        ("text-no", "'no'", true),
        ("text-FALSE", "'FALSE'", false),
        ("text-falsey", "'false, kept'", false),
        ("integer-one", "1", false),
        ("integer-zero", "0", false),
    ];
    let rows: Vec<KoboHighlight> = values
        .iter()
        .map(|(id, _, _)| KoboHighlight::new(id, "OEBPS/ch1.xhtml", "Some text.", None))
        .collect();
    let (_root, device) = device_with(&KoboLayout::new(176), rows);
    let conn = database(&device);
    for (id, value, _) in values {
        conn.execute(
            &format!("UPDATE Bookmark SET Hidden = {value} WHERE BookmarkID = ?1"),
            [id],
        )
        .unwrap();
    }
    // `Hidden` is a `BOOL` column (numeric affinity): the text `1` becomes an integer.
    let kind: String = conn
        .query_row(
            "SELECT typeof(Hidden) FROM Bookmark WHERE BookmarkID = 'text-one'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(kind, "integer");
    drop(conn);
    let shown: Vec<String> = device
        .read_annotations()
        .unwrap()
        .into_iter()
        .map(|a| a.id)
        .collect();
    for (id, _, hidden) in values {
        assert_eq!(!shown.contains(&id.to_owned()), hidden, "{id}");
    }
}

/// A new collection has the values of the device's own migration: `Id` is the
/// `InternalName`, and `Type` is empty.
#[test]
fn a_new_collection_has_the_values_of_the_devices_own_collections() {
    let (root, device) = device_with(&KoboLayout::new(176), Vec::new());
    let write = DeviceWrite {
        collection_adds: vec![Membership {
            collection: "Classics".into(),
            content_id: BOOK.into(),
        }],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(
            &write,
            &root.path().join("backups"),
            Timestamp(1_790_000_000_000),
        )
        .unwrap();
    let (id, internal, kind, synced): (String, String, String, String) = database(&device)
        .query_row(
            "SELECT Id, InternalName, Type, _IsSynced FROM Shelf WHERE Name = 'Classics'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        (
            id.as_str(),
            internal.as_str(),
            kind.as_str(),
            synced.as_str()
        ),
        ("Classics", "Classics", "", "false")
    );
    let mut members = device.read_collections().unwrap().unwrap();
    members.sort();
    assert_eq!(
        members
            .iter()
            .map(|m| m.collection.as_str())
            .collect::<Vec<_>>(),
        ["Classics", "Favourites"]
    );
}

/// `ShelfContent.ShelfName` holds the `InternalName` of the collection, and `Name` is the
/// name on the screen. The system collections `Wishlist` and `ReadingList` are not the
/// user's, and Readwyn never writes them.
#[test]
fn collections_go_by_their_internal_name_and_the_system_collections_stay_out() {
    let (root, device) = device_with(&KoboLayout::new(176), Vec::new());
    let conn = database(&device);
    conn.execute_batch(
        "INSERT INTO Shelf (CreationDate, Id, InternalName, LastModified, Name, Type,
             _IsDeleted, _IsVisible, _IsSynced)
         VALUES ('2026-01-09T20:47:22Z', 'a1b2', 'a1b2', '2026-01-09T20:47:22Z', 'Sci-fi', '',
             'false', 'true', 'true'),
            ('2026-01-09T20:47:22Z', 'ReadingList', 'ReadingList', '2026-01-09T20:47:22Z',
             'Reading list', NULL, 'false', 'true', 'true');
         INSERT INTO ShelfContent (ShelfName, ContentId, DateModified, _IsDeleted, _IsSynced)
         VALUES ('a1b2', 'file:///mnt/onboard/Books/A - B.kepub.epub', '2026-01-09T20:47:22Z',
             'false', 'true'),
            ('ReadingList', 'file:///mnt/onboard/Books/A - B.kepub.epub',
             '2026-01-09T20:47:22Z', 'false', 'true');",
    )
    .unwrap();
    drop(conn);
    let mut members: Vec<String> = device
        .read_collections()
        .unwrap()
        .unwrap()
        .into_iter()
        .map(|m| m.collection)
        .collect();
    members.sort();
    assert_eq!(members, ["Favourites", "Sci-fi"]);
    let write = DeviceWrite {
        collection_removes: vec![Membership {
            collection: "Sci-fi".into(),
            content_id: BOOK.into(),
        }],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(
            &write,
            &root.path().join("backups"),
            Timestamp(1_790_000_000_000),
        )
        .unwrap();
    let deleted: String = database(&device)
        .query_row(
            "SELECT _IsDeleted FROM ShelfContent WHERE ShelfName = 'a1b2'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(deleted, "true");
    for name in ["ReadingList", "Wishlist", "readinglist"] {
        let write = DeviceWrite {
            collection_adds: vec![Membership {
                collection: name.into(),
                content_id: BOOK.into(),
            }],
            ..DeviceWrite::default()
        };
        let error = device
            .write_annotations(
                &write,
                &root.path().join("backups"),
                Timestamp(1_790_000_100_000),
            )
            .expect_err(name);
        assert!(error.to_string().contains(name), "{error}");
    }
    let shelves: i64 = database(&device)
        .query_row("SELECT COUNT(*) FROM Shelf", [], |r| r.get(0))
        .unwrap();
    assert_eq!(shelves, 3);
}

/// A collection with an empty `Type` is a collection of the user, as `UserTag` and NULL.
#[test]
fn a_collection_with_an_empty_type_is_the_users() {
    let (_root, device) = device_with(&KoboLayout::new(176), Vec::new());
    database(&device)
        .execute("UPDATE Shelf SET Type = '' WHERE Name = 'Favourites'", [])
        .unwrap();
    assert_eq!(device.read_collections().unwrap().unwrap().len(), 1);
}

/// Step 138 of firmware 4.7.10364 and later writes the date of the old rows of
/// `WordList` in the SQLite form `YYYY-MM-DD HH:MM:SS`, in UTC.
#[test]
fn a_word_date_in_the_sqlite_form_reads_as_utc() {
    let (_root, device) = device_with(&KoboLayout::new(143), Vec::new());
    ryn_fixtures::kobo::add_word(&device.mount, "Laconic", BOOK, "-en", "2017-12-01 08:05:09");
    ryn_fixtures::kobo::add_word(&device.mount, "Terse", BOOK, "-en", "");
    let words = device.read_words().unwrap().unwrap();
    let date = |text: &str| words.iter().find(|w| w.text == text).unwrap().created;
    assert_eq!(
        date("Laconic"),
        Timestamp::parse_rfc3339("2017-12-01T08:05:09Z")
    );
    assert_eq!(date("Terse"), None);
}

fn new_bookmark(device: &KoboDevice) -> NewBookmark {
    NewBookmark {
        id: "mac-1".into(),
        volume_id: BOOK.into(),
        content_id: device
            .chapter_content_id(BOOK, "OEBPS/ch1.xhtml")
            .unwrap()
            .unwrap(),
        start: ("span#kobo\\.2\\.1".into(), 0),
        end: ("span#kobo\\.2\\.1".into(), 9),
        text: "Fear is t".into(),
        note: None,
        chapter_progress: 0.25,
        created: Timestamp(1_790_000_000_123),
        modified: Timestamp(1_790_000_050_000),
        color: ryn_api::HighlightColor::Yellow,
    }
}

/// The safe choice of the `UserID` of a new row is the `UserID` of the `user` row, or an
/// empty `UserID` on a device without a user. The `UserID` of older rows can be of another
/// account.
#[test]
fn a_highlight_of_a_device_without_a_user_has_no_user() {
    let mut old = KoboHighlight::new("old", "OEBPS/ch1.xhtml", "An old line.", None);
    old.kind = Some("highlight".into());
    let (root, device) = device_with(&KoboLayout::new(176), vec![old]);
    database(&device)
        .execute("UPDATE Bookmark SET UserID = 'an-old-account'", [])
        .unwrap();
    let write = DeviceWrite {
        inserts: vec![new_bookmark(&device)],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(
            &write,
            &root.path().join("backups"),
            Timestamp(1_790_000_100_000),
        )
        .unwrap();
    let user: Option<String> = database(&device)
        .query_row(
            "SELECT UserID FROM Bookmark WHERE BookmarkID = 'mac-1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(user, None);
}

fn adding_with(files: &[&str]) -> bool {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[KoboBook::new("Books/A - B.kepub.epub", "B", "A")]);
    for file in files {
        let path = mount.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"book").unwrap();
    }
    let device = ryn_kobo::detect(root.path()).remove(0);
    device.adding_books().unwrap()
}

/// A file that the device never imports does not block a write: the device skips a path
/// with `/cover.`, `/thumb.`, or `/folder.`, the trash folders of other systems, the
/// subfolders of `Digital Editions`, its own data folders, and a type that it does not
/// take. A book in a folder whose name starts with a dot is imported, so it counts.
#[test]
fn only_the_files_that_the_device_imports_count_as_books_to_add() {
    let skipped = [
        "Books/cover.epub",
        "Books/Thumb.pdf",
        "folder.mobi",
        "$RECYCLE.BIN/Old.epub",
        ".Trash-1000/files/Old.epub",
        "Digital Editions/Thumbnails/A.epub",
        ".kobo/kepub/A.kepub.epub",
        ".kobo-images/A.epub",
        "Books/A.kepub",
        "Books/A.azw",
        "Books/._A.epub",
    ];
    for file in skipped {
        assert!(!adding_with(&[file]), "{file}");
    }
    let imported = [
        ".books/A.epub",
        "Digital Editions/A.epub",
        "Books/A.fb2",
        "Books/A.html",
        ".kobo/custom/A.epub",
    ];
    for file in imported {
        assert!(adding_with(&[file]), "{file}");
    }
}

/// The row of a text, HTML, RTF, or FB2 file can belong to its converted file: the device
/// compares the path without the extension.
#[test]
fn a_text_file_with_the_row_of_its_converted_file_is_not_a_book_to_add() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[KoboBook::new("Books/Notes.epub", "Notes", "A")]);
    fs::write(mount.join("Books/Notes.txt"), b"text").unwrap();
    let device = ryn_kobo::detect(root.path()).remove(0);
    assert!(!device.adding_books().unwrap());
}

/// The Kobo-made Tolinos of firmware 5.x write their device ID in `.kobo/version`: 690,
/// 691, 692, 693, and 695.
#[test]
fn a_tolino_has_its_model_name_and_works_through_the_kobo_code() {
    assert_eq!(ryn_kobo::model_name(690), Some("Tolino Vision Color"));
    assert_eq!(ryn_kobo::model_name(691), Some("Tolino Shine 5"));
    assert_eq!(ryn_kobo::model_name(692), Some("Tolino"));
    assert_eq!(ryn_kobo::model_name(693), Some("Tolino Shine Color"));
    assert_eq!(ryn_kobo::model_name(695), Some("Tolino Shine 5"));
    let (root, device) = device_with(&KoboLayout::new(220), Vec::new());
    fs::write(
        device.mount.join(".kobo/version"),
        "N0000000000000,4.9.77,5.18.279364,4.9.77,4.9.77,00000000-0000-0000-0000-000000000691\n",
    )
    .unwrap();
    let version = device.version().unwrap();
    assert_eq!(version.product_id, Some(691));
    assert_eq!(version.firmware.as_deref(), Some("5.18.279364"));
    let write = DeviceWrite {
        inserts: vec![new_bookmark(&device)],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(
            &write,
            &root.path().join("backups"),
            Timestamp(1_790_000_100_000),
        )
        .unwrap();
    assert_eq!(device.read_annotations().unwrap().len(), 1);
}
