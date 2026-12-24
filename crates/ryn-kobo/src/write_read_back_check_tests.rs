use super::*;
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, drop_collections, write_device};

const VOLUME: &str = "file:///mnt/onboard/Books/A - B.kepub.epub";

fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
    let mut existing = KoboHighlight::new("kobo-1", "OEBPS/ch1.xhtml", "Made on the Kobo.", None);
    existing.color = 2;
    book.highlights = vec![existing];
    book.collections = vec!["Favourites".into()];
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = crate::detect(root.path()).remove(0);
    (root, device)
}

fn database(device: &KoboDevice) -> Connection {
    Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap()
}

fn member(collection: &str) -> Membership {
    Membership {
        collection: collection.into(),
        content_id: VOLUME.into(),
    }
}

fn new_bookmark(id: &str, content_id: String) -> NewBookmark {
    NewBookmark {
        id: id.into(),
        volume_id: VOLUME.into(),
        content_id,
        start: ("span#kobo\\.2\\.1".into(), 0),
        end: ("span#kobo\\.2\\.1".into(), 9),
        text: "Fear is t".into(),
        note: None,
        chapter_progress: 0.25,
        created: Timestamp(1_790_000_000_123),
        modified: Timestamp(1_790_000_050_000),
        color: HighlightColor::Green,
    }
}

fn check_fails(device: &KoboDevice, write: &DeviceWrite) -> bool {
    let conn = database(device);
    matches!(
        check(&conn, write, &Places::new()),
        Err(KoboError::Invalid(_))
    )
}

#[test]
fn mut_a_write_is_empty_only_without_any_change() {
    assert!(DeviceWrite::default().is_empty());
    let cases = [
        DeviceWrite {
            inserts: vec![new_bookmark("mac-1", "chapter".into())],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            updates: vec![BookmarkChange {
                id: "kobo-1".into(),
                note: NoteChange::Set(None),
                color: HighlightColor::Yellow,
                modified: None,
            }],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            deletes: vec!["kobo-1".into()],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            books: vec![BookChange {
                content_id: VOLUME.into(),
                ..BookChange::default()
            }],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            word_inserts: vec![NewWord {
                text: "forlornness".into(),
                volume_id: VOLUME.into(),
                dict_suffix: "-en".into(),
                created: Timestamp(1_790_000_000_000),
            }],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            word_updates: vec![WordChange {
                text: "forlornness".into(),
                volume_id: VOLUME.into(),
                created: Timestamp(1_790_000_000_000),
            }],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            word_deletes: vec!["forlornness".into()],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            collection_adds: vec![member("Classics")],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            collection_removes: vec![member("Favourites")],
            ..DeviceWrite::default()
        },
    ];
    for (n, write) in cases.iter().enumerate() {
        assert!(!write.is_empty(), "the write {n} has one change");
    }
}

#[test]
fn mut_the_check_refuses_a_highlight_that_is_not_as_changed() {
    let (_root, device) = device();
    let change = |note: Option<&str>, color| DeviceWrite {
        updates: vec![BookmarkChange {
            id: "kobo-1".into(),
            note: NoteChange::Set(note.map(str::to_owned)),
            color,
            modified: None,
        }],
        ..DeviceWrite::default()
    };
    assert!(!check_fails(&device, &change(None, HighlightColor::Blue)));
    assert!(
        check_fails(&device, &change(Some("A note."), HighlightColor::Blue)),
        "a row without the note of the change passes the check"
    );
    assert!(
        check_fails(&device, &change(None, HighlightColor::Pink)),
        "a row without the colour of the change passes the check"
    );
}

#[test]
fn mut_the_check_refuses_a_highlight_that_is_still_there() {
    let (_root, device) = device();
    let write = DeviceWrite {
        deletes: vec!["kobo-1".into()],
        ..DeviceWrite::default()
    };
    assert!(check_fails(&device, &write));
    let gone = DeviceWrite {
        deletes: vec!["mac-9".into()],
        ..DeviceWrite::default()
    };
    assert!(!check_fails(&device, &gone));
}

#[test]
fn mut_the_check_refuses_reading_values_that_are_not_as_written() {
    let (_root, device) = device();
    let book = |change: BookChange| DeviceWrite {
        books: vec![BookChange {
            content_id: VOLUME.into(),
            ..change
        }],
        ..DeviceWrite::default()
    };
    assert!(!check_fails(
        &device,
        &book(BookChange {
            read_status: Some(0),
            progress: Some((0, None)),
            time_spent_seconds: Some(0),
            ..BookChange::default()
        })
    ));
    assert!(
        check_fails(
            &device,
            &book(BookChange {
                read_status: Some(2),
                ..BookChange::default()
            })
        ),
        "a book without the status of the write passes the check"
    );
    assert!(
        check_fails(
            &device,
            &book(BookChange {
                progress: Some((50, None)),
                ..BookChange::default()
            })
        ),
        "a book without the percent of the write passes the check"
    );
}

#[test]
fn mut_the_check_refuses_collections_that_are_not_as_written() {
    let (_root, device) = device();
    let adds = |name: &str| DeviceWrite {
        collection_adds: vec![member(name)],
        ..DeviceWrite::default()
    };
    let removes = |name: &str| DeviceWrite {
        collection_removes: vec![member(name)],
        ..DeviceWrite::default()
    };
    assert!(!check_fails(&device, &adds("Favourites")));
    assert!(!check_fails(&device, &removes("Classics")));
    assert!(
        check_fails(&device, &adds("Classics")),
        "a book that is not in the collection of an add passes the check"
    );
    assert!(
        check_fails(&device, &removes("Favourites")),
        "a book that is still in the collection of a remove passes the check"
    );
}

#[test]
fn mut_a_new_row_takes_the_user_of_the_user_table() {
    let (root, device) = device();
    database(&device)
        .execute_batch(
            "INSERT INTO user (UserID, UserKey) VALUES ('user-of-the-table', 'key');
             UPDATE Bookmark SET UserID = 'user-of-the-bookmarks';",
        )
        .unwrap();
    let content_id = device
        .chapter_content_id(VOLUME, "OEBPS/ch1.xhtml")
        .unwrap()
        .expect("the chapter is in the content table");
    let write = DeviceWrite {
        inserts: vec![new_bookmark("mac-1", content_id)],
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
    assert_eq!(user.as_deref(), Some("user-of-the-table"));
}

#[test]
fn mut_a_database_without_collection_tables_gets_no_write() {
    let (root, device) = device();
    drop_collections(&device.mount);
    let writes = [
        DeviceWrite {
            deletes: vec!["kobo-1".into()],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            collection_adds: vec![member("Classics")],
            ..DeviceWrite::default()
        },
        DeviceWrite {
            collection_removes: vec![member("Favourites")],
            ..DeviceWrite::default()
        },
    ];
    for (n, write) in writes.iter().enumerate() {
        let error = device
            .write_annotations(
                write,
                &root.path().join("backups"),
                Timestamp(1_790_000_100_000 + n as i64 * 1_000),
            )
            .unwrap_err();
        assert!(
            matches!(
                &error,
                KoboError::UnknownLayout {
                    problem: crate::layout::LayoutProblem::Table { table: "Shelf", .. },
                    ..
                }
            ),
            "write {n}: {error}"
        );
    }
    let count: i64 = database(&device)
        .query_row("SELECT COUNT(*) FROM Bookmark", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
    assert!(!root.path().join("backups").exists());
}

#[test]
fn mut_a_chapter_is_found_by_each_form_of_its_content_id() {
    let (_root, device) = device();
    let cases = [
        (
            "file:///mnt/onboard/Books/Bang.epub",
            "/mnt/onboard/Books/Bang.epub!OEBPS/ch1.xhtml",
        ),
        (
            "file:///mnt/onboard/Books/Slash.epub",
            "/mnt/onboard/Books/Slash.epub(0)/OEBPS/ch1.xhtml",
        ),
        (
            "file:///mnt/onboard/Books/Paren.epub",
            "/mnt/onboard/Books/Paren.epub(0)OEBPS/ch1.xhtml",
        ),
    ];
    let conn = database(&device);
    for (volume, id) in cases {
        conn.execute(
            "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, ___UserID)
             VALUES (?1, '9', 'application/xhtml+xml', ?2, 'Chapter', '')",
            rusqlite::params![id, volume],
        )
        .unwrap();
    }
    drop(conn);
    for (volume, id) in cases {
        assert_eq!(
            device
                .chapter_content_id(volume, "OEBPS/ch1.xhtml")
                .unwrap()
                .as_deref(),
            Some(id),
            "{volume}"
        );
    }
}

fn add_chapter(device: &KoboDevice, volume: &str, id: &str) {
    database(device)
        .execute(
            "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, ___UserID)
             VALUES (?1, '9', 'application/xhtml+xml', ?2, 'Chapter', '')",
            rusqlite::params![id, volume],
        )
        .unwrap();
}

#[test]
fn a_chapter_is_found_by_an_id_with_a_number_sign_before_its_file_name() {
    let (_root, device) = device();
    for (volume, id) in [
        (
            "file:///mnt/onboard/Books/Skeet - C# in Depth.kepub.epub",
            "/mnt/onboard/Books/Skeet - C# in Depth.kepub.epub!OEBPS!ch1.xhtml",
        ),
        (
            "file:///mnt/onboard/Books/Skeet - F#.kepub.epub",
            "/mnt/onboard/Books/Skeet - F#.kepub.epub!OEBPS!ch1.xhtml#p3",
        ),
        (
            "file:///mnt/onboard/Books/Plain.epub",
            "file:///mnt/onboard/Books/Plain.epub#(0)OEBPS/ch1.xhtml",
        ),
        (
            "file:///mnt/onboard/Books/C# plain.epub",
            "file:///mnt/onboard/Books/C# plain.epub#(0)OEBPS/ch1.xhtml#p3",
        ),
    ] {
        add_chapter(&device, volume, id);
        let found = device.chapter_content_id(volume, "OEBPS/ch1.xhtml");
        assert_eq!(found.unwrap().as_deref(), Some(id), "{volume}");
        let other = device.chapter_content_id(volume, "OEBPS/ch2.xhtml");
        assert_eq!(other.unwrap(), None, "{volume}");
    }
}

#[test]
fn a_chapter_is_found_in_a_book_whose_name_is_in_decomposed_unicode() {
    let (_root, device) = device();
    let book = "/mnt/onboard/Books/Cafe\u{301}.kepub.epub";
    let volume = format!("file://{book}");
    let id = format!("{book}!OEBPS!ch1.xhtml");
    add_chapter(&device, &volume, &id);
    let found = device.chapter_content_id(&volume, "OEBPS/ch1.xhtml");
    assert_eq!(found.unwrap(), Some(id));
}
