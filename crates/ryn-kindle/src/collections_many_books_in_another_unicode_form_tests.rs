// Tests of `KindleDevice::write_collections` in `crates/ryn-kindle/src/collections.rs`
// (`docs/security.md`, "A lookup in a list of the data uses a map or an index"): a write
// that puts many books into collections finds their files through one read of each folder.

use std::time::Duration;

use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, write_kindle};

/// The book files of the Kindle, named in NFD, all in `documents/`.
const ON_DEVICE: usize = 20_000;

/// The books that the write puts into a collection.
const ADDED: usize = 2_000;

/// The budget of CPU time of the write (`ryn_test_rules::cpu`). A read of the folder of
/// 20,000 names for each added book takes far longer. The write took 1.4 s under nextest
/// on 2026-12-18, so the budget is about ten times that.
const BUDGET: Duration = Duration::from_secs(15);

/// A classic Kindle of many books whose names macOS wrote in NFD: the write of the
/// collections of many of them ends in time. Each book cost a read of the whole folder
/// before (`ryn_device::files::found_device_file`) on a file system that compares names
/// byte for byte.
#[test]
fn fix_a_collection_of_many_books_named_in_nfd_is_written_in_time() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let book = KindleBook::new(
        "documents/Dune - Frank Herbert.mobi",
        BookSpec::new("Dune", "Frank Herbert"),
        0x0000_ABCD,
    );
    write_kindle(&mount, std::slice::from_ref(&book));
    for i in 0..ON_DEVICE {
        fs::write(
            mount.join(format!("documents/Cafe\u{301} {i:05}.mobi")),
            b"x",
        )
        .unwrap();
    }
    let device = KindleDevice::at(&mount).unwrap();
    assert_eq!(device.generation, Generation::Classic);
    let adds: Vec<Membership> = (0..ADDED)
        .map(|i| Membership {
            collection: "Many".into(),
            content_id: format!("documents/Caf\u{e9} {i:05}.mobi"),
        })
        .collect();
    let backups = root.path().join("backups");
    let report = ryn_test_rules::cpu::within(
        BUDGET,
        &format!("the collection of {ADDED} books of a Kindle of {ON_DEVICE} books named in NFD"),
        move || device.write_collections(&adds, &[], &backups, Timestamp(1)),
    )
    .unwrap_or_else(|error| panic!("the write failed: {error}"));
    assert_eq!(report.added, ADDED as u32);
}
