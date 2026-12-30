use super::*;
use crate::send::DetailsChange;
use crate::write::{BookChange, BookmarkChange, DeviceWrite, NewWord, NoteChange, WordChange};
use crate::{KoboDevice, detect};
use ryn_api::{HighlightColor, Timestamp};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use unicode_normalization::UnicodeNormalization;

const BOOK: &str = "file:///mnt/onboard/Books/A - B.kepub.epub";
const CHAPTERS: &str = "/mnt/onboard/Books/A - B.kepub.epub!";

fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
    let highlight = KoboHighlight::new("kobo-1", "OEBPS/ch1.xhtml", "The harbor.", None);
    book.highlights = vec![highlight];
    book.words = vec![("harbor".into(), "2026-01-09T20:47:22Z".into())];
    book.collections = vec!["Favourites".into()];
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = detect(root.path()).remove(0);
    (root, device)
}

fn sql(device: &KoboDevice, batch: &str) {
    Connection::open(device.mount.join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .execute_batch(batch)
        .unwrap();
}

fn count(device: &KoboDevice, query: &str) -> i64 {
    Connection::open(device.mount.join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .query_row(query, [], |r| r.get(0))
        .unwrap()
}

fn text_of(device: &KoboDevice, query: &str) -> String {
    Connection::open(device.mount.join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .query_row(query, [], |r| r.get(0))
        .unwrap()
}

#[test]
fn an_error_of_sqlite_shows_a_message_of_the_locale_and_no_text_of_sqlite() {
    let error = KoboError::from(rusqlite::Error::InvalidQuery);
    assert_eq!(error.to_string(), text!("kobo-database-unreadable"));
    let (_root, device) = device();
    sql(&device, "DROP TABLE content;");
    let error = device.read_books().unwrap_err();
    assert!(!error.to_string().contains(['\n', '\r']), "{error}");
    assert!(!error.to_string().contains("SELECT"), "{error}");
    std::fs::write(device.database(), "This is not a database. ".repeat(100)).unwrap();
    let error = device.read_books().unwrap_err();
    assert_eq!(error.to_string(), text!("kobo-database-unreadable"));
}

#[test]
fn a_content_table_that_computes_its_values_refuses_the_database() {
    for batch in [
        "ALTER TABLE content RENAME TO zoo_content;
         CREATE VIEW content AS SELECT * FROM zoo_content;",
        "ALTER TABLE content ADD COLUMN Zoo TEXT GENERATED ALWAYS AS ('x') VIRTUAL;",
    ] {
        let (_root, device) = device();
        sql(&device, batch);
        for error in [
            device.read_books().unwrap_err(),
            device.read_annotations().unwrap_err(),
            device.left_out().unwrap_err(),
        ] {
            assert_eq!(
                error.to_string(),
                text!("kobo-database-unusable"),
                "{batch}"
            );
        }
    }
}

#[test]
fn a_bookmark_view_or_a_narrow_bookmark_table_leaves_out_only_the_highlights() {
    for batch in [
        "DROP TABLE Bookmark;
         CREATE VIEW Bookmark AS
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n)
             SELECT 'zoo-' || i AS BookmarkID,
                    'file:///mnt/onboard/Books/A - B.kepub.epub' AS VolumeID,
                    'x' AS ContentID, 'p' AS StartContainerPath,
                    -99 AS StartContainerChildIndex, 0 AS StartOffset,
                    'p' AS EndContainerPath, -99 AS EndContainerChildIndex, 1 AS EndOffset,
                    'The harbor ' || i AS Text, NULL AS Annotation,
                    NULL AS ExtraAnnotationData, NULL AS DateCreated,
                    0.5 AS ChapterProgress, 'false' AS Hidden, NULL AS Version,
                    NULL AS DateModified, NULL AS Creator, NULL AS UUID, NULL AS UserID,
                    NULL AS SyncTime, 'false' AS Published, NULL AS ContextString,
                    'highlight' AS Type, 0 AS Color
             FROM n;",
        "DROP TABLE Bookmark;
         CREATE TABLE Bookmark (BookmarkID TEXT NOT NULL, VolumeID TEXT NOT NULL, Text TEXT,
             PRIMARY KEY (BookmarkID));
         INSERT INTO Bookmark VALUES
             ('zoo-narrow', 'file:///mnt/onboard/Books/A - B.kepub.epub', 'The harbor');",
    ] {
        let (_root, device) = device();
        sql(&device, batch);
        assert_eq!(device.read_annotations().unwrap(), Vec::new(), "{batch}");
        assert_eq!(device.read_books().unwrap().len(), 1, "{batch}");
        assert_eq!(device.read_words().unwrap().unwrap().len(), 1, "{batch}");
        assert_eq!(
            device.left_out().unwrap(),
            LeftOut {
                unread: vec![Part::Highlights],
                unwritten: Vec::new(),
            },
            "{batch}"
        );
    }
}

#[test]
fn views_of_the_ratings_the_collections_and_the_words_leave_them_out() {
    let (_root, device) = device();
    sql(
        &device,
        "DROP TABLE ratings;
         CREATE VIEW ratings AS SELECT 'file:///mnt/onboard/Books/A - B.kepub.epub' AS ContentID,
             4 AS Rating, '2025-03-30T11:15:15Z' AS DateModified;
         DROP TABLE ShelfContent;
         CREATE VIEW ShelfContent AS SELECT 'Slow' AS ShelfName,
             'file:///mnt/onboard/Books/A - B.kepub.epub' AS ContentId,
             NULL AS DateModified, 'false' AS _IsDeleted, 'true' AS _IsSynced;
         DROP TABLE WordList;
         CREATE VIEW WordList AS SELECT 'slow' AS Text,
             'file:///mnt/onboard/Books/A - B.kepub.epub' AS VolumeId, '-en' AS DictSuffix,
             '2026-01-09T20:47:22Z' AS DateCreated;",
    );
    let books = device.read_books().unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].rating, None);
    assert_eq!(device.read_collections().unwrap(), None);
    assert_eq!(device.read_words().unwrap(), None);
    assert_eq!(device.read_annotations().unwrap().len(), 1);
    assert_eq!(
        device.left_out().unwrap().unread,
        [Part::Ratings, Part::Collections, Part::Words]
    );
}

#[test]
fn triggers_leave_out_the_writes_of_their_tables() {
    let (root, device) = device();
    sql(
        &device,
        "CREATE TABLE zoo_fill (b BLOB);
         CREATE TRIGGER zoo_words AFTER INSERT ON WordList BEGIN
             INSERT INTO zoo_fill VALUES (zeroblob(1000)); END;
         CREATE TRIGGER zoo_content AFTER UPDATE ON content BEGIN
             INSERT INTO zoo_fill VALUES (zeroblob(1000)); END;",
    );
    assert_eq!(device.read_books().unwrap().len(), 1);
    assert_eq!(device.read_words().unwrap().unwrap().len(), 1);
    assert_eq!(
        device.left_out().unwrap(),
        LeftOut {
            unread: Vec::new(),
            unwritten: vec![Part::ReadingValues, Part::Words],
        }
    );
    let columns = "ReadStatus || ',' || ___PercentRead || ',' || Title";
    let book = format!("SELECT {columns} FROM content WHERE ContentType = 6");
    let before = text_of(&device, &book);
    let change = |change: BookChange| DeviceWrite {
        books: vec![BookChange {
            content_id: BOOK.into(),
            ..change
        }],
        ..DeviceWrite::default()
    };
    let writes = [
        (
            Part::Words,
            DeviceWrite {
                word_inserts: vec![NewWord {
                    text: "ephemeral".into(),
                    volume_id: BOOK.into(),
                    dict_suffix: "-en".into(),
                    created: Timestamp(1_790_000_000_000),
                }],
                ..DeviceWrite::default()
            },
        ),
        (
            Part::Words,
            DeviceWrite {
                word_updates: vec![WordChange {
                    text: "harbor".into(),
                    volume_id: "file:///mnt/onboard/Books/Other.epub".into(),
                    created: Timestamp(1_790_000_000_000),
                }],
                ..DeviceWrite::default()
            },
        ),
        (
            Part::Words,
            DeviceWrite {
                word_deletes: vec!["harbor".into()],
                ..DeviceWrite::default()
            },
        ),
        (
            Part::ReadingValues,
            change(BookChange {
                read_status: Some(1),
                ..BookChange::default()
            }),
        ),
        (
            Part::ReadingValues,
            change(BookChange {
                progress: Some((50, None)),
                ..BookChange::default()
            }),
        ),
        (
            Part::ReadingValues,
            DeviceWrite {
                details: vec![DetailsChange {
                    content_id: BOOK.into(),
                    details: ryn_formats::PackageDetails {
                        title: "A new title".into(),
                        ..Default::default()
                    },
                    file_size: 1,
                }],
                ..DeviceWrite::default()
            },
        ),
    ];
    for (n, (part, write)) in writes.iter().enumerate() {
        let report = device
            .write_annotations(
                write,
                &root.path().join("backups"),
                Timestamp(1_790_000_100_000),
            )
            .unwrap();
        assert_eq!(report.left_out, [*part], "write {n}");
        assert_eq!(
            (
                report.words_inserted,
                report.words_updated,
                report.words_deleted,
                report.books
            ),
            (0, 0, 0, 0),
            "write {n}"
        );
        assert_eq!(text_of(&device, &book), before, "write {n}");
        assert_eq!(
            text_of(
                &device,
                "SELECT group_concat(Text || VolumeId) FROM WordList"
            ),
            format!("harbor{BOOK}"),
            "write {n}"
        );
    }
    assert_eq!(count(&device, "SELECT COUNT(*) FROM zoo_fill"), 0);
}

#[test]
fn a_text_in_a_number_column_reads_as_no_number() {
    let (_root, device) = device();
    sql(
        &device,
        "UPDATE content SET ReadStatus = 'two', ___PercentRead = 'half',
             TimeSpentReading = 'long', RestOfBookEstimate = 'soon'
         WHERE ContentType = '6';
         INSERT INTO ratings (ContentID, Rating, DateModified)
             VALUES ('file:///mnt/onboard/Books/A - B.kepub.epub', 'five', 'yesterday');
         UPDATE Bookmark SET StartOffset = 'start', EndOffset = 'end',
             StartContainerChildIndex = 'first', ChapterProgress = 'most', Color = 'yellow';",
    );
    let books = device.read_books().unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].read_status, 0);
    assert_eq!(books[0].time_spent_seconds, None);
    assert_eq!(books[0].rest_estimate_seconds, None);
    assert_eq!(books[0].rating, None);
    let found = device.read_annotations().unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].chapter_progress.abs() < f32::EPSILON);
    assert_eq!(found[0].start, None);
}

#[test]
fn a_text_that_is_not_utf8_gets_replacement_characters_or_leaves_out_its_row() {
    let (_root, device) = device();
    sql(
        &device,
        "UPDATE content SET Title = CAST(X'42726F6B656E20C3' AS TEXT),
             Attribution = CAST(X'5A6F6FC0AF' AS TEXT)
         WHERE ContentType = '6';
         UPDATE Bookmark SET Text = 'The ' || CAST(X'EDA080' AS TEXT) || ' harbor';
         INSERT INTO Shelf (Id, Name, Type, _IsDeleted)
             VALUES ('zoo', CAST(X'FFFE' AS TEXT), 'UserTag', 'false');
         INSERT INTO ShelfContent (ShelfName, ContentId, _IsDeleted)
             VALUES (CAST(X'FFFE' AS TEXT), 'file:///mnt/onboard/Books/A - B.kepub.epub',
                 'false');
         INSERT INTO WordList (Text, VolumeId, DictSuffix, DateCreated)
             VALUES (CAST(X'FF' AS TEXT), 'file:///mnt/onboard/Books/A - B.kepub.epub',
                 '-en', '2026-01-09T20:47:22Z');",
    );
    let books = device.read_books().unwrap();
    assert_eq!(books[0].title, "Broken \u{FFFD}");
    assert!(
        books[0]
            .attribution
            .as_deref()
            .unwrap()
            .contains('\u{FFFD}')
    );
    let found = device.read_annotations().unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].text.contains('\u{FFFD}'));
    let collections = device.read_collections().unwrap().unwrap();
    let names: Vec<&str> = collections.iter().map(|m| m.collection.as_str()).collect();
    assert_eq!(names, ["Favourites"]);
    let words = device.read_words().unwrap().unwrap();
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(texts, ["harbor"]);
}

#[test]
fn a_value_over_the_text_limit_is_no_value_or_leaves_out_its_highlight() {
    let (_root, device) = device();
    sql(
        &device,
        "UPDATE content SET Title = replace(hex(zeroblob(524289)), '0', 'T')
         WHERE ContentType = '6';
         UPDATE Bookmark SET Text = replace(hex(zeroblob(524289)), '0', 'w');",
    );
    let books = device.read_books().unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].title, "Books/A - B.kepub.epub");
    assert_eq!(device.read_annotations().unwrap(), Vec::new());
}

#[test]
fn chapter_indexes_past_32_bits_keep_their_order() {
    let (_root, device) = device();
    sql(
        &device,
        &format!(
            "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, VolumeIndex,
                                  ___UserID)
             VALUES ('{CHAPTERS}!high.xhtml', '9', 'application/xhtml+xml', '{BOOK}',
                     'high.xhtml', 4294967299, ''),
                    ('{CHAPTERS}!decoy.xhtml', '9', 'application/xhtml+xml', '{BOOK}',
                     'decoy.xhtml', 3, ''),
                    ('{CHAPTERS}!past.xhtml', '9', 'application/xhtml+xml', '{BOOK}',
                     'past.xhtml', 4294967296, ''),
                    ('{CHAPTERS}!decoy.xhtml-1', '899', 'application/x-kobo-epub+zip',
                     '{BOOK}', 'A heading at 3', 1, ''),
                    ('{CHAPTERS}!past.xhtml-1', '899', 'application/x-kobo-epub+zip',
                     '{BOOK}', 'A heading past 4294967295', 2, '');
             UPDATE Bookmark SET ContentID = '{CHAPTERS}!high.xhtml';"
        ),
    );
    let found = device.read_annotations().unwrap();
    assert_eq!(
        found[0].chapter_title.as_deref(),
        Some("A heading past 4294967295")
    );
    assert_eq!(found[0].chapter_index, Some(u32::MAX));
}

#[test]
fn a_highlight_has_the_last_heading_at_or_before_its_chapter() {
    let (_root, device) = device();
    sql(&device, "DELETE FROM content WHERE ContentType = 899;");
    let heading = |(place, index): (i64, i64)| {
        format!(
            "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, VolumeIndex,
                 ___UserID)
             VALUES ('{CHAPTERS}!part{index}.xhtml', '9', 'application/xhtml+xml', '{BOOK}',
                 'part{index}.xhtml', {index}, ''),
                 ('{CHAPTERS}!part{index}.xhtml-1', '899', 'application/x-kobo-epub+zip',
                 '{BOOK}', 'Part {index}', {place}, '');"
        )
    };
    let headings = [(3, 70), (1, 30), (4, 90), (0, 10), (2, 50)];
    sql(&device, &headings.map(heading).concat());
    for (chapter, title) in [
        (9, None),
        (10, Some("Part 10")),
        (49, Some("Part 30")),
        (50, Some("Part 50")),
        (89, Some("Part 70")),
        (1000, Some("Part 90")),
    ] {
        sql(
            &device,
            &format!(
                "UPDATE content SET VolumeIndex = {chapter}
                 WHERE ContentID IN (SELECT ContentID FROM Bookmark);"
            ),
        );
        let found = device.read_annotations().unwrap();
        assert_eq!(
            found[0].chapter_title.as_deref(),
            title,
            "chapter {chapter}"
        );
    }
}

#[test]
fn twin_paths_of_two_unicode_forms_stay_two_books_with_their_own_highlights() {
    let root = tempfile::tempdir().unwrap();
    let composed = "Books/Caf\u{E9}.epub";
    let decomposed: String = composed.nfd().collect();
    assert_ne!(composed, decomposed);
    let mut stranger = KoboBook::new(&decomposed, "Twin Stranger", "Other Author");
    let line = KoboHighlight::new(
        "zoo-twin",
        "ch1.xhtml",
        "The stranger keeps this quayside line.",
        None,
    );
    stranger.highlights = vec![line];
    let books = [KoboBook::new(composed, "Zoo Book", "Zoo Author"), stranger];
    write_device(&root.path().join("KOBOeReader"), &books);
    let device = detect(root.path()).remove(0);
    let found = device.read_books().unwrap();
    let mut paths: Vec<&str> = found.iter().map(|b| b.path.as_str()).collect();
    paths.sort();
    let mut expected = vec![composed, decomposed.as_str()];
    expected.sort();
    assert_eq!(paths, expected);
    let highlights = device.read_annotations().unwrap();
    assert_eq!(highlights.len(), 1);
    assert_eq!(highlights[0].book_path, decomposed);
}

#[cfg(unix)]
#[test]
fn a_shm_file_with_another_name_is_never_opened() {
    let (_root, device) = device();
    let book = device.mount.join("Books/A - B.kepub.epub");
    let before = std::fs::read(&book).unwrap();
    std::fs::hard_link(&book, device.mount.join(".kobo/KoboReader.sqlite-shm")).unwrap();
    assert!(device.checked_database().is_err());
    let error = device.read_books().unwrap_err();
    assert!(
        matches!(&error, KoboError::Invalid(m) if m.contains("has another name")),
        "{error}"
    );
    assert_eq!(std::fs::read(&book).unwrap(), before);
}

#[test]
fn a_write_to_a_damaged_database_is_refused_before_the_backup() {
    let (root, device) = device();
    sql(
        &device,
        "PRAGMA writable_schema = ON;
         UPDATE sqlite_master SET rootpage = (SELECT rootpage FROM sqlite_master
             WHERE name = 'content' AND type = 'table')
         WHERE name = 'Bookmark' AND type = 'table';",
    );
    let write = DeviceWrite {
        word_inserts: vec![NewWord {
            text: "ephemeral".into(),
            volume_id: BOOK.into(),
            dict_suffix: "-en".into(),
            created: Timestamp(1_790_000_000_000),
        }],
        ..DeviceWrite::default()
    };
    let backups = root.path().join("backups");
    let error = device
        .write_annotations(&write, &backups, Timestamp(1_790_000_100_000))
        .unwrap_err();
    assert_eq!(error.to_string(), text!("kobo-damaged-write"));
    assert!(!backups.exists());
}

#[test]
fn a_change_reaches_a_highlight_whose_other_values_are_damaged() {
    for (damage, note, note_after) in [
        (
            "Text = 'The ' || CAST(X'EDA080' AS TEXT) || ' harbor'",
            NoteChange::Set(Some("Now a note.".into())),
            "Now a note.",
        ),
        (
            "ContentID = CAST(X'FF' AS TEXT)",
            NoteChange::Set(Some("Now a note.".into())),
            "Now a note.",
        ),
        (
            "StartContainerPath = CAST(X'FF' AS TEXT), StartOffset = 'start'",
            NoteChange::Set(Some("Now a note.".into())),
            "Now a note.",
        ),
        (
            "Annotation = 'My ' || CAST(X'C3' AS TEXT)",
            NoteChange::Keep,
            "My \u{FFFD}",
        ),
    ] {
        let (root, device) = device();
        sql(&device, &format!("UPDATE Bookmark SET {damage};"));
        let write = DeviceWrite {
            updates: vec![BookmarkChange {
                id: "kobo-1".into(),
                note,
                color: HighlightColor::Pink,
                modified: None,
            }],
            ..DeviceWrite::default()
        };
        let report = device
            .write_annotations(
                &write,
                &root.path().join("backups"),
                Timestamp(1_790_000_100_000),
            )
            .unwrap_or_else(|e| panic!("{damage}: {e}"));
        assert_eq!(report.updated, 1, "{damage}");
        let found = device.read_annotations().unwrap();
        assert_eq!(found.len(), 1, "{damage}");
        assert_eq!(found[0].note.as_deref(), Some(note_after), "{damage}");
        assert_eq!(found[0].color, Some(HighlightColor::Pink), "{damage}");
    }
}
