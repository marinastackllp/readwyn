//! `macs.json` keeps what a newer version wrote: a rewrite keeps each key that this version
//! does not know, in the file and in the record of a Mac (`ryn_core::kept_json`).

use super::*;
use ryn_protocol::keys::HybridKey;

const T: Timestamp = Timestamp(1_800_000_000_000);

/// `macs.json` with Mac `b` at the level `level`, and a key of a newer version in the file
/// and in the record.
fn file_with(path: &Path, level: &str) {
    let file = serde_json::json!({
        "macs": [{
            "id": "b",
            "name": "Mac B",
            "level": level,
            "public_key": HybridKey::generate().public(),
            "paired_at": T,
            "last_connected": null,
            "future": 2,
        }],
        "removed": [],
        "future": 1,
    });
    fs::write(path, serde_json::to_vec(&file).unwrap()).unwrap();
}

fn file(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn a_rewrite_of_macs_json_keeps_the_keys_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("macs.json");
    file_with(&path, "reading");
    let mut macs = Macs::load(&path).unwrap();
    macs.connected("b", Timestamp(T.0 + 1));
    let after = file(&path);
    assert_eq!(after["future"], 1, "{after}");
    assert_eq!(after["macs"][0]["future"], 2, "{after}");
    assert_eq!(after["macs"][0]["last_connected"], T.0 + 1, "{after}");
}

/// A level of a newer version reads as Guest, and the server starts. The file keeps the
/// level until the owner changes the level of that Mac.
#[test]
fn an_unknown_level_reads_as_guest_and_stays_until_the_owner_changes_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("macs.json");
    file_with(&path, "owner");
    let mut macs = Macs::load(&path).unwrap();
    assert_eq!(macs.level("b"), Some(Level::Guest));
    macs.connected("b", Timestamp(T.0 + 1));
    assert_eq!(file(&path)["macs"][0]["level"], "owner");
    macs.set_level("b", Level::Reading).unwrap();
    assert_eq!(file(&path)["macs"][0]["level"], "reading");
    assert_eq!(file(&path)["macs"][0]["future"], 2);
}

/// The owner sets Guest, the level that a level of a newer version reads as: the file holds
/// `guest`, and a newer version no longer gives the level that the owner removed.
#[test]
fn the_owner_sets_guest_over_a_level_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("macs.json");
    file_with(&path, "owner");
    let mut macs = Macs::load(&path).unwrap();
    macs.set_level("b", Level::Guest).unwrap();
    assert_eq!(file(&path)["macs"][0]["level"], "guest");
    assert_eq!(file(&path)["macs"][0]["future"], 2);
    assert_eq!(file(&path)["future"], 1);
}
