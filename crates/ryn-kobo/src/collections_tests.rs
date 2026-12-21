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
    // The values of the collections that the device makes itself (`docs/devices/kobo.md`).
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

/// A collection that the user renamed on the Kobo keeps its `InternalName` (the key of
/// `ShelfContent`) and its `Id`, and gets a new `Name`. A library shelf with the old name is
/// another collection: the write makes it with an `Id` and an `InternalName` of its own, and
/// the books of the renamed collection stay where they are.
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
    // A second write finds the new collection by its name.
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
