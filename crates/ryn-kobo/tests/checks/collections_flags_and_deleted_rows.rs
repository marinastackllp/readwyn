use rusqlite::Connection;
use ryn_api::Timestamp;
use ryn_device::Membership;
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_kobo::KoboDevice;
use ryn_kobo::write::DeviceWrite;

const DUNE: &str = "file:///mnt/onboard/Books/Herbert - Dune.kepub.epub";
const EMMA: &str = "file:///mnt/onboard/Books/Austen - Emma.kepub.epub";

/// A device with Dune in "Favourites" and "Sci-fi", and Emma in no collection.
fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut dune = KoboBook::new("Books/Herbert - Dune.kepub.epub", "Dune", "Herbert");
    dune.collections = vec!["Favourites".into(), "Sci-fi".into()];
    let emma = KoboBook::new("Books/Austen - Emma.kepub.epub", "Emma", "Austen");
    write_device(&root.path().join("KOBOeReader"), &[dune, emma]);
    let device = ryn_kobo::detect(root.path()).remove(0);
    (root, device)
}

fn database(device: &KoboDevice) -> Connection {
    Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap()
}

fn member(collection: &str, content_id: &str) -> Membership {
    Membership {
        collection: collection.into(),
        content_id: content_id.into(),
    }
}

/// `LastModified` and `_IsDeleted` of the `Shelf` row of `name`.
fn shelf_row(device: &KoboDevice, name: &str) -> (String, String) {
    database(device)
        .query_row(
            "SELECT LastModified, _IsDeleted FROM Shelf WHERE Name = ?1",
            [name],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap()
}

/// The device reads an integer flag as false and the text `true` as true
/// ([`ryn_kobo::device_flag`]).
#[test]
fn mut_only_a_text_flag_marks_a_row_as_deleted() {
    let (_root, device) = device();
    let conn = database(&device);
    conn.execute(
        "UPDATE ShelfContent SET _IsDeleted = 1 WHERE ShelfName = 'Favourites'",
        [],
    )
    .unwrap();
    conn.execute(
        "UPDATE ShelfContent SET _IsDeleted = 'true' WHERE ShelfName = 'Sci-fi'",
        [],
    )
    .unwrap();
    conn.execute("UPDATE Shelf SET _IsDeleted = 1", []).unwrap();
    // The column is a `BOOL` (numeric affinity): the integer stays an integer.
    let kinds: Vec<String> = conn
        .prepare("SELECT typeof(_IsDeleted) FROM ShelfContent ORDER BY ShelfName")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(kinds, ["integer", "text"]);
    drop(conn);
    assert_eq!(
        device.read_collections().unwrap(),
        Some(vec![member("Favourites", DUNE)])
    );
}

#[test]
fn mut_adding_a_book_to_a_deleted_collection_brings_the_collection_back() {
    let (root, device) = device();
    database(&device)
        .execute(
            "UPDATE Shelf SET _IsDeleted = 'true' WHERE Name = 'Sci-fi'",
            [],
        )
        .unwrap();
    assert_eq!(
        device.read_collections().unwrap(),
        Some(vec![member("Favourites", DUNE)])
    );
    let write = DeviceWrite {
        collection_adds: vec![member("Sci-fi", EMMA)],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(
            &write,
            &root.path().join("backups"),
            Timestamp(1_800_000_000_000),
        )
        .expect("the deleted collection is used again");
    let collections = device.read_collections().unwrap().unwrap();
    assert!(
        collections.contains(&member("Sci-fi", EMMA)),
        "{collections:?}"
    );
    assert_eq!(shelf_row(&device, "Sci-fi").1, "false");
    let shelves: i64 = database(&device)
        .query_row(
            "SELECT COUNT(*) FROM Shelf WHERE Name = 'Sci-fi'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(shelves, 1);
}

#[test]
fn mut_adding_a_book_to_an_existing_collection_leaves_its_collection_row() {
    let (root, device) = device();
    let before = shelf_row(&device, "Favourites");
    assert_eq!(before, ("2026-01-09T20:47:22Z".into(), "false".into()));
    let write = DeviceWrite {
        collection_adds: vec![member("Favourites", EMMA)],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(
            &write,
            &root.path().join("backups"),
            Timestamp(1_800_000_000_000),
        )
        .unwrap();
    assert!(
        device
            .read_collections()
            .unwrap()
            .unwrap()
            .contains(&member("Favourites", EMMA))
    );
    // Only the book row is new: the `Shelf` row of a collection that exists stays as it
    // was, also its `LastModified`.
    assert_eq!(shelf_row(&device, "Favourites"), before);
}
