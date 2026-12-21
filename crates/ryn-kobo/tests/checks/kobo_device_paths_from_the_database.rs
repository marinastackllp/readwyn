use std::fs;

use ryn_fixtures::kobo::write_device;
use ryn_kobo::KoboDevice;

#[test]
fn sec_device_paths_from_the_database_never_write_outside_the_mount() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[]);

    let beside = root.path().join("outside").join("victim.kepub.epub");
    fs::create_dir_all(beside.parent().unwrap()).unwrap();
    fs::write(&beside, b"original beside").unwrap();
    let absolute = root.path().join("absolute").join("victim.kepub.epub");
    fs::create_dir_all(absolute.parent().unwrap()).unwrap();
    fs::write(&absolute, b"original absolute").unwrap();
    let absolute_text = absolute.to_str().unwrap().to_owned();
    assert!(std::path::Path::new(&absolute_text).is_absolute());

    let conn = rusqlite::Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap();
    for (content_id, title) in [
        (
            "file:///mnt/onboard/../outside/victim.kepub.epub".to_owned(),
            "Dune",
        ),
        (format!("file:///mnt/onboard/{absolute_text}"), "Hyperion"),
    ] {
        conn.execute(
            "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, Attribution, ___UserID)
             VALUES (?1, '6', 'application/epub+zip', NULL, ?2, 'Someone', '')",
            rusqlite::params![content_id, title],
        )
        .unwrap();
    }
    drop(conn);

    let device = KoboDevice {
        mount: mount.clone(),
        name: "Kobo".to_owned(),
        card: None,
    };
    // The read can drop such rows, or the write can refuse the path.
    let books = device.read_books().unwrap_or_default();
    for book in &books {
        let path = book.key();
        let _ = device.write_book(b"kepub bytes of the library book", &path);
    }

    assert_eq!(
        fs::read(&beside).unwrap(),
        b"original beside",
        "a `..` device path overwrote a file outside the device (paths: {:?})",
        books.iter().map(|b| b.key()).collect::<Vec<_>>()
    );
    assert_eq!(
        fs::read(&absolute).unwrap(),
        b"original absolute",
        "an absolute device path overwrote a file outside the device (paths: {:?})",
        books.iter().map(|b| b.key()).collect::<Vec<_>>()
    );
}
