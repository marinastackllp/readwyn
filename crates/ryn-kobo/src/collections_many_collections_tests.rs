use super::*;
use crate::write::DeviceWrite;
use std::time::Duration;

use ryn_api::Timestamp;
use ryn_fixtures::kobo::{KoboBook, add_empty_collection, write_device};

const EMMA: &str = "file:///mnt/onboard/Books/Austen - Emma.kepub.epub";

const COLLECTIONS: usize = 10_000;

/// About ten times the CPU time of the write. A scan of `Shelf` for each name would read about 100
/// million rows.
/// The test raises `WRITE_TIME_LIMIT` (5 s on the clock), because the write passed it on a busy
/// computer.
const WRITE_BUDGET: Duration = Duration::from_secs(10);

fn name(i: usize) -> String {
    format!("{i:05}{}", "x".repeat(495))
}

#[test]
fn sec_a_write_of_many_long_collections_ends_and_reads_again() {
    let root = tempfile::tempdir().unwrap();
    let emma = KoboBook::new("Books/Austen - Emma.kepub.epub", "Emma", "Austen");
    write_device(&root.path().join("KOBOeReader"), &[emma]);
    let device = crate::detect(root.path()).remove(0);
    add_empty_collection(&device.mount, &name(7));
    let conn = Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute(
        "UPDATE Shelf SET _IsDeleted = 'true' WHERE Name = ?1",
        [name(7)],
    )
    .unwrap();
    drop(conn);

    let write = DeviceWrite {
        collection_adds: (0..COLLECTIONS)
            .map(|i| Membership {
                collection: name(i),
                content_id: EMMA.to_owned(),
            })
            .collect(),
        ..DeviceWrite::default()
    };
    let backups = root.path().join("backups");
    let (device, report) = ryn_test_rules::cpu::within(
        WRITE_BUDGET,
        &format!("a write of {COLLECTIONS} collections with names of 500 bytes"),
        move || {
            crate::write::TEST_TIME_LIMIT.set(Some(Duration::from_secs(600)));
            let report = device.write_annotations(&write, &backups, Timestamp(1_800_000_000_000));
            (device, report)
        },
    );
    let report = report.unwrap();
    assert_eq!(report.collections_added, COLLECTIONS as u32);

    let collections = device.read_collections().unwrap().unwrap();
    assert_eq!(collections.len(), COLLECTIONS);
    let conn = Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
    let (rows, live): (i64, i64) = conn
        .query_row(
            "SELECT COUNT(*), SUM(_IsDeleted = 'false') FROM Shelf",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((rows, live), (COLLECTIONS as i64, COLLECTIONS as i64));
}
