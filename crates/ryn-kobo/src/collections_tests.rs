use super::*;
use crate::write::DeviceWrite;
use ryn_api::Timestamp;
use ryn_fixtures::kobo::{KoboBook, add_empty_collection, drop_collections, write_device};

const DUNE: &str = "file:///mnt/onboard/Books/Herbert - Dune.kepub.epub";
const EMMA: &str = "file:///mnt/onboard/Books/Austen - Emma.kepub.epub";

fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut dune = KoboBook::new("Books/Herbert - Dune.kepub.epub", "Dune", "Herbert");
    dune.collections = vec!["Favourites".into(), "Sci-fi".into()];
    let emma = KoboBook::new("Books/Austen - Emma.kepub.epub", "Emma", "Austen");
    write_device(&root.path().join("KOBOeReader"), &[dune, emma]);
    let device = crate::detect(root.path()).remove(0);
    (root, device)
}

fn member(collection: &str, content_id: &str) -> Membership {
    Membership {
        collection: collection.into(),
        content_id: content_id.into(),
    }
}

#[test]
fn reads_the_books_of_each_collection() {
    let (_root, device) = device();
    assert_eq!(
        device.read_collections().unwrap(),
        Some(vec![member("Favourites", DUNE), member("Sci-fi", DUNE)])
    );
}

#[test]
fn deleted_rows_and_other_kinds_of_shelves_do_not_count() {
    let (_root, device) = device();
    let conn = Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute(
        "UPDATE ShelfContent SET _IsDeleted = 'true' WHERE ShelfName = 'Sci-fi'",
        [],
    )
    .unwrap();
    conn.execute(
        "UPDATE Shelf SET Type = 'SystemTag' WHERE Name = 'Favourites'",
        [],
    )
    .unwrap();
    assert_eq!(device.read_collections().unwrap(), Some(Vec::new()));
}

#[test]
fn a_firmware_without_collections_has_none() {
    let (_root, device) = device();
    drop_collections(&device.mount);
    assert_eq!(device.read_collections().unwrap(), None);
}

#[test]
fn the_guarded_write_adds_and_removes_books_of_collections() {
    let (root, device) = device();
    add_empty_collection(&device.mount, "Empty");
    let write = DeviceWrite {
        collection_adds: vec![
            member("Classics", EMMA),
            member("Empty", EMMA),
            member("Favourites", EMMA),
        ],
        collection_removes: vec![member("Sci-fi", DUNE)],
        ..DeviceWrite::default()
    };
    let report = device
        .write_annotations(
            &write,
            &root.path().join("backups"),
            Timestamp(1_800_000_000_000),
        )
        .unwrap();
    assert!(report.backup.is_file());
    assert_eq!(report.collections_added, 3);
    assert_eq!(report.collections_removed, 1);
    assert_eq!(
        device.read_collections().unwrap(),
        Some(vec![
            member("Classics", EMMA),
            member("Empty", EMMA),
            member("Favourites", EMMA),
            member("Favourites", DUNE),
        ])
    );
    let conn = Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
    let (id, internal, kind, deleted, visible, created): (
        String,
        String,
        String,
        String,
        String,
        String,
    ) = conn
        .query_row(
            "SELECT Id, InternalName, Type, _IsDeleted, _IsVisible, CreationDate
                 FROM Shelf WHERE Name = 'Classics'",
            [],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(id, "Classics");
    assert_eq!(internal, "Classics");
    assert_eq!(kind, "");
    assert_eq!((deleted.as_str(), visible.as_str()), ("false", "true"));
    assert!(created.ends_with('Z'), "{created}");
    let removed: String = conn
        .query_row(
            "SELECT _IsDeleted FROM ShelfContent WHERE ShelfName = 'Sci-fi'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(removed, "true");
    let shelves: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM Shelf WHERE Name = 'Favourites'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(shelves, 1);
    let again = DeviceWrite {
        collection_adds: vec![member("Sci-fi", DUNE)],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(
            &again,
            &root.path().join("backups"),
            Timestamp(1_800_000_100_000),
        )
        .unwrap();
    assert!(
        device
            .read_collections()
            .unwrap()
            .unwrap()
            .contains(&member("Sci-fi", DUNE))
    );
    assert!(!device.mount.join(".kobo/KoboReader.sqlite-wal").exists());
}

#[test]
fn a_new_collection_gets_an_internal_name_that_no_other_collection_has() {
    let (root, device) = device();
    let conn = Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute(
        "UPDATE Shelf SET Name = 'Old Favourites' WHERE InternalName = 'Favourites'",
        [],
    )
    .unwrap();
    drop(conn);
    let write = DeviceWrite {
        collection_adds: vec![member("Favourites", EMMA)],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(&write, &root.path().join("backups"), Timestamp(0))
        .unwrap();
    assert_eq!(
        device.read_collections().unwrap(),
        Some(vec![
            member("Favourites", EMMA),
            member("Old Favourites", DUNE),
            member("Sci-fi", DUNE),
        ])
    );
    let write = DeviceWrite {
        collection_adds: vec![member("Favourites", DUNE)],
        collection_removes: vec![member("Favourites", EMMA)],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(&write, &root.path().join("backups"), Timestamp(0))
        .unwrap();
    assert_eq!(
        device.read_collections().unwrap(),
        Some(vec![
            member("Favourites", DUNE),
            member("Old Favourites", DUNE),
            member("Sci-fi", DUNE),
        ])
    );
}

#[test]
fn a_shelf_with_the_screen_name_of_a_collection_of_the_kobo_gets_its_own_collection() {
    for (internal, kind, deleted) in [
        ("ReadingList", None, "false"),
        ("ReadingList", None, "true"),
        ("a1b2", Some("CustomTag"), "false"),
    ] {
        let (root, device) = device();
        let conn = Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
        conn.execute(
            "INSERT INTO Shelf (Id, InternalName, Name, Type, _IsDeleted, _IsVisible, _IsSynced)
             VALUES (?1, ?1, 'Reading list', ?2, ?3, 'true', 'true')",
            rusqlite::params![internal, kind, deleted],
        )
        .unwrap();
        let write = DeviceWrite {
            collection_adds: vec![member("Reading list", DUNE), member("Favourites", EMMA)],
            ..DeviceWrite::default()
        };
        device
            .write_annotations(&write, &root.path().join("backups"), Timestamp(0))
            .unwrap_or_else(|error| panic!("{internal} {kind:?} {deleted}: {error}"));
        assert_eq!(
            device.read_collections().unwrap(),
            Some(vec![
                member("Favourites", EMMA),
                member("Favourites", DUNE),
                member("Reading list", DUNE),
                member("Sci-fi", DUNE),
            ])
        );
        let of_the_kobo: (String, i64) = conn
            .query_row(
                "SELECT _IsDeleted,
                    (SELECT COUNT(*) FROM ShelfContent WHERE ShelfName = InternalName)
                 FROM Shelf WHERE InternalName = ?1",
                [internal],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(of_the_kobo, (deleted.to_owned(), 0), "{internal} {kind:?}");
    }
}

fn second_sci_fi(device: &KoboDevice, deleted: &str) -> Connection {
    let conn = Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute_batch(&format!(
        "INSERT INTO Shelf (Id, InternalName, Name, Type, _IsDeleted, _IsVisible, _IsSynced)
         VALUES ('uuid-2', 'uuid-2', 'Sci-fi', 'UserTag', 'false', 'true', 'true');
         INSERT INTO ShelfContent (ShelfName, ContentId, DateModified, _IsDeleted, _IsSynced)
         VALUES ('uuid-2', '{DUNE}', '2026-01-09T20:47:22Z', 'false', 'true');
         UPDATE Shelf SET _IsDeleted = '{deleted}' WHERE Name = 'Sci-fi';"
    ))
    .unwrap();
    conn
}

#[test]
fn a_removal_takes_the_book_out_of_each_collection_of_the_name() {
    let (root, device) = device();
    second_sci_fi(&device, "false");
    let write = DeviceWrite {
        collection_adds: vec![member("Favourites", EMMA)],
        collection_removes: vec![member("Sci-fi", DUNE)],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(&write, &root.path().join("backups"), Timestamp(0))
        .unwrap();
    assert_eq!(
        device.read_collections().unwrap(),
        Some(vec![member("Favourites", EMMA), member("Favourites", DUNE)])
    );
}

#[test]
fn an_add_brings_back_only_one_of_the_deleted_collections_of_the_name() {
    let (root, device) = device();
    let conn = second_sci_fi(&device, "true");
    let write = DeviceWrite {
        collection_adds: vec![member("Sci-fi", EMMA)],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(&write, &root.path().join("backups"), Timestamp(0))
        .unwrap();
    assert!(
        device
            .read_collections()
            .unwrap()
            .unwrap()
            .contains(&member("Sci-fi", EMMA))
    );
    let live: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM Shelf WHERE Name = 'Sci-fi' AND _IsDeleted = 'false'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(live, 1);
}
