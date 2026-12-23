use super::*;
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, KoboLayout, write_device_at};

fn device() -> (tempfile::TempDir, KoboDevice) {
    device_with(Vec::new())
}

fn device_with(more: Vec<KoboHighlight>) -> (tempfile::TempDir, KoboDevice) {
    device_at(&KoboLayout::owners_libra_colour(), more)
}

fn device_at(layout: &KoboLayout, more: Vec<KoboHighlight>) -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
    let mut existing = KoboHighlight::new("kobo-1", "OEBPS/ch1.xhtml", "Made on the Kobo.", None);
    existing.color = 2;
    book.highlights = vec![existing];
    book.highlights.extend(more);
    write_device_at(&root.path().join("KOBOeReader"), &[book], layout);
    let device = crate::detect(root.path()).remove(0);
    // The real database is in WAL mode.
    Connection::open(device.database())
        .unwrap()
        .query_row("PRAGMA journal_mode = WAL", [], |r| r.get::<_, String>(0))
        .unwrap();
    (root, device)
}

fn new_bookmark(device: &KoboDevice, id: &str) -> NewBookmark {
    let volume = "file:///mnt/onboard/Books/A - B.kepub.epub".to_owned();
    NewBookmark {
        id: id.into(),
        content_id: device
            .chapter_content_id(&volume, "OEBPS/ch1.xhtml")
            .unwrap()
            .expect("the chapter is in the content table"),
        volume_id: volume,
        start: ("span#kobo\\.2\\.1".into(), 0),
        end: ("span#kobo\\.2\\.1".into(), 9),
        text: "Fear is t".into(),
        note: Some("A note from the Mac.".into()),
        chapter_progress: 0.25,
        created: Timestamp(1_790_000_000_123),
        modified: Timestamp(1_790_000_050_000),
        color: HighlightColor::Green,
    }
}

#[test]
fn timestamps_are_written_as_the_kobo_writes_them() {
    let at = Timestamp::parse_rfc3339("2026-10-03T20:19:47.911Z").unwrap();
    assert_eq!(created_text(at), "2026-10-03T20:19:47.911");
    assert_eq!(modified_text(at), "2026-10-03T20:19:47Z");
}

#[test]
fn new_rows_look_like_the_rows_of_the_kobo() {
    let (root, device) = device();
    let backups = root.path().join("backups");
    let write = DeviceWrite {
        inserts: vec![new_bookmark(&device, "mac-1")],
        ..DeviceWrite::default()
    };
    let report = device
        .write_annotations(&write, &backups, Timestamp(1_790_000_100_000))
        .unwrap();
    assert_eq!(report.inserted, 1);
    assert!(!device.database().with_extension("sqlite-wal").exists());
    assert!(!device.database().with_extension("sqlite-shm").exists());
    let conn = device.read_only().unwrap();
    #[allow(clippy::type_complexity)]
    let row: (
        String,
        i64,
        i64,
        String,
        String,
        String,
        String,
        i64,
        Option<Vec<u8>>,
        String,
        String,
    ) = conn
        .query_row(
            "SELECT ContentID, StartContainerChildIndex, EndContainerChildIndex, Hidden,
                        Published, Type, DateCreated, Color, ExtraAnnotationData, DateModified,
                        EndContainerPath
                 FROM Bookmark WHERE BookmarkID = 'mac-1'",
            [],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                    r.get(9)?,
                    r.get(10)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        row.0,
        "/mnt/onboard/Books/A - B.kepub.epub!!OEBPS/ch1.xhtml"
    );
    assert_eq!((row.1, row.2), (-99, -99));
    assert_eq!((row.3.as_str(), row.4.as_str()), ("false", "false"));
    assert_eq!(row.5, "note");
    assert_eq!(row.6, created_text(Timestamp(1_790_000_000_123)));
    assert_eq!(row.7, 3, "green is 3");
    assert_eq!(row.8, None);
    // The Kobo shows `DateModified`: the time of the highlight, not of the sync.
    assert_eq!(row.9, modified_text(Timestamp(1_790_000_050_000)));
    assert_eq!(row.10, "span#kobo\\.2\\.1");
    let found = device.read_annotations().unwrap();
    let mine = found.iter().find(|a| a.id == "mac-1").unwrap();
    assert_eq!(mine.color, Some(HighlightColor::Green));
    assert_eq!(mine.note.as_deref(), Some("A note from the Mac."));
    assert_eq!(mine.start, Some(("kobo.2.1".into(), 0)));
    let before = Connection::open(&report.backup).unwrap();
    let count: i64 = before
        .query_row("SELECT COUNT(*) FROM Bookmark", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
    assert!(report.backup.starts_with(&backups));
}

#[test]
fn rows_change_and_go_and_a_failed_write_changes_nothing() {
    let (root, device) = device();
    let backups = root.path().join("backups");
    let write = DeviceWrite {
        updates: vec![BookmarkChange {
            id: "kobo-1".into(),
            note: NoteChange::Set(Some("Now a note.".into())),
            color: HighlightColor::Pink,
            modified: Some(Timestamp(1_790_000_150_000)),
        }],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(&write, &backups, Timestamp(1_790_000_200_000))
        .unwrap();
    let found = device.read_annotations().unwrap();
    assert_eq!(found[0].note.as_deref(), Some("Now a note."));
    assert_eq!(found[0].kind, ryn_api::AnnotationKind::Note);
    assert_eq!(found[0].color, Some(HighlightColor::Pink));
    assert_eq!(found[0].modified, Some(Timestamp(1_790_000_150_000)));
    let mut duplicate = new_bookmark(&device, "kobo-1");
    duplicate.text = "Duplicate.".into();
    let failing = DeviceWrite {
        inserts: vec![duplicate],
        deletes: vec!["kobo-1".into()],
        ..DeviceWrite::default()
    };
    assert!(
        device
            .write_annotations(&failing, &backups, Timestamp(1_790_000_300_000))
            .is_err()
    );
    assert_eq!(device.read_annotations().unwrap().len(), 1);
    let delete = DeviceWrite {
        deletes: vec!["kobo-1".into()],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(&delete, &backups, Timestamp(1_790_000_400_000))
        .unwrap();
    assert!(device.read_annotations().unwrap().is_empty());
    assert!(
        device
            .write_annotations(&write, &backups, Timestamp(1_790_000_500_000))
            .is_err()
    );
    assert_eq!(fs::read_dir(&backups).unwrap().count(), 4);
}

#[test]
fn reading_values_go_to_the_content_and_ratings_tables() {
    let (root, device) = device();
    let backups = root.path().join("backups");
    let last_read = Timestamp::parse_rfc3339("2026-10-05T08:00:00.250Z").unwrap();
    let write = DeviceWrite {
        books: vec![BookChange {
            content_id: "file:///mnt/onboard/Books/A - B.kepub.epub".into(),
            read_status: Some(1),
            progress: Some((37, Some(last_read))),
            rating: Some(4),
            time_spent_seconds: Some(5400),
        }],
        ..DeviceWrite::default()
    };
    let report = device
        .write_annotations(&write, &backups, Timestamp(1_790_000_100_000))
        .unwrap();
    assert_eq!(report.books, 1);
    let book = device.read_books().unwrap().remove(0);
    assert_eq!(book.read_status, 1);
    assert_eq!(book.percent_read, Some(37.0));
    assert_eq!(book.last_read, Some(last_read));
    assert_eq!(book.time_spent_seconds, Some(5400));
    assert_eq!(book.rating, Some((8, Some(Timestamp(1_790_000_100_000)))));
    let conn = device.read_only().unwrap();
    let (first_time, date): (String, String) = conn
        .query_row(
            "SELECT FirstTimeReading, DateLastRead FROM content WHERE ContentType = 6",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    drop(conn);
    assert_eq!(first_time, "false");
    assert_eq!(date, "2026-10-05T08:00:00.250");
    let again = DeviceWrite {
        books: vec![BookChange {
            content_id: "file:///mnt/onboard/Books/A - B.kepub.epub".into(),
            read_status: Some(0),
            rating: Some(2),
            ..BookChange::default()
        }],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(&again, &backups, Timestamp(1_790_000_200_000))
        .unwrap();
    let book = device.read_books().unwrap().remove(0);
    assert_eq!(book.read_status, 0);
    assert_eq!(book.rating.map(|r| r.0), Some(4));
    assert!(!device.database().with_extension("sqlite-wal").exists());
    let missing = DeviceWrite {
        books: vec![BookChange {
            content_id: "file:///mnt/onboard/Books/Gone.kepub.epub".into(),
            read_status: Some(2),
            ..BookChange::default()
        }],
        deletes: vec!["kobo-1".into()],
        ..DeviceWrite::default()
    };
    assert!(
        device
            .write_annotations(&missing, &backups, Timestamp(1_790_000_300_000))
            .is_err()
    );
    assert_eq!(device.read_annotations().unwrap().len(), 1);
}

#[test]
fn nothing_is_written_while_the_kobo_adds_books() {
    let (_root, device) = device();
    fs::write(device.mount.join("Books/New - Book.kepub.epub"), b"new").unwrap();
    assert!(device.adding_books().unwrap());
    let write = DeviceWrite {
        deletes: vec!["kobo-1".into()],
        ..DeviceWrite::default()
    };
    let error = device
        .write_annotations(&write, &device.mount.join("../backups"), Timestamp(1))
        .unwrap_err();
    assert!(error.to_string().contains("still adding"));
    assert_eq!(device.read_annotations().unwrap().len(), 1);
}

#[test]
fn a_hidden_row_of_a_new_highlight_is_shown_again() {
    let mut hidden = KoboHighlight::new("mac-1", "OEBPS/ch1.xhtml", "Old text of the row.", None);
    hidden.hidden = true;
    let (root, device) = device_with(vec![hidden]);
    assert!(
        device
            .read_annotations()
            .unwrap()
            .iter()
            .all(|a| a.id != "mac-1")
    );
    let backups = root.path().join("backups");
    let write = DeviceWrite {
        inserts: vec![new_bookmark(&device, "mac-1")],
        books: vec![BookChange {
            content_id: "file:///mnt/onboard/Books/A - B.kepub.epub".into(),
            read_status: Some(1),
            ..BookChange::default()
        }],
        ..DeviceWrite::default()
    };
    let report = device
        .write_annotations(&write, &backups, Timestamp(1_790_000_100_000))
        .unwrap();
    assert_eq!(report.inserted, 1);
    assert_eq!(device.read_books().unwrap()[0].read_status, 1);
    let conn = device.read_only().unwrap();
    let (count, hidden): (i64, String) = conn
        .query_row(
            "SELECT COUNT(*), MAX(Hidden) FROM Bookmark WHERE BookmarkID = 'mac-1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    drop(conn);
    assert_eq!((count, hidden.as_str()), (1, "false"));
    let found = device.read_annotations().unwrap();
    let mine = found.iter().find(|a| a.id == "mac-1").unwrap();
    assert_eq!(mine.text, "Fear is t");
    assert_eq!(mine.note.as_deref(), Some("A note from the Mac."));
    assert_eq!(mine.color, Some(HighlightColor::Green));
    assert_eq!(mine.created, Some(Timestamp(1_790_000_000_123)));
    assert_eq!(mine.modified, Some(Timestamp(1_790_000_050_000)));
}

#[test]
fn highlights_are_written_on_a_firmware_without_type_and_color() {
    // Database version 163 (firmware 4.28): no `Type` (164) and no `Color` (175).
    let (root, device) = device_at(&KoboLayout::new(163), Vec::new());
    let backups = root.path().join("backups");
    let write = DeviceWrite {
        inserts: vec![new_bookmark(&device, "mac-1")],
        updates: vec![BookmarkChange {
            id: "kobo-1".into(),
            note: NoteChange::Set(Some("Now a note.".into())),
            color: HighlightColor::Pink,
            modified: Some(Timestamp(1_790_000_150_000)),
        }],
        ..DeviceWrite::default()
    };
    let report = device
        .write_annotations(&write, &backups, Timestamp(1_790_000_200_000))
        .unwrap();
    assert_eq!((report.inserted, report.updated), (1, 1));
    let found = device.read_annotations().unwrap();
    assert_eq!(found.len(), 2);
    let mine = found.iter().find(|a| a.id == "mac-1").unwrap();
    assert_eq!(mine.note.as_deref(), Some("A note from the Mac."));
    assert_eq!(mine.kind, ryn_api::AnnotationKind::Note);
    // Without the `Color` column the device gives no colour.
    assert_eq!(mine.color, None);
    let changed = found.iter().find(|a| a.id == "kobo-1").unwrap();
    assert_eq!(changed.note.as_deref(), Some("Now a note."));
    assert_eq!(changed.kind, ryn_api::AnnotationKind::Note);
    assert_eq!(changed.modified, Some(Timestamp(1_790_000_150_000)));
}

#[test]
fn a_backup_leaves_out_an_empty_wal_file() {
    let (root, device) = device();
    let backups = root.path().join("backups");
    // An empty `-wal` file holds no change: a stopped open of the database can leave one.
    fs::write(device.database().with_extension("sqlite-wal"), b"").unwrap();
    let backup = device
        .backup(&backups, Timestamp(1_790_000_100_000))
        .unwrap();
    assert!(backup.exists());
    assert!(!backup.with_extension("sqlite-wal").exists());
}

#[test]
fn a_backup_keeps_a_wal_file_with_changes() {
    let (root, device) = device();
    let backups = root.path().join("backups");
    fs::write(device.database().with_extension("sqlite-wal"), b"changes").unwrap();
    let backup = device
        .backup(&backups, Timestamp(1_790_000_100_000))
        .unwrap();
    assert_eq!(
        fs::read(backup.with_extension("sqlite-wal")).unwrap(),
        b"changes"
    );
}
