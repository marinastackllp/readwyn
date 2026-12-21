//! The helpers of the tests that check the files of a Kobo after a read or a write: the
//! files of `.kobo`, the state that the Kobo reads from its database, and a database with
//! a `-wal` file that holds changes.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use rusqlite::Connection;

use crate::KoboDevice;

/// Each file of the folder `.kobo` of the device, with its bytes.
pub(crate) fn kobo_files(device: &KoboDevice) -> BTreeMap<String, Vec<u8>> {
    let folder = device.mount.join(".kobo");
    fs::read_dir(&folder)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            (
                entry.file_name().to_string_lossy().into_owned(),
                if entry.file_type().unwrap().is_file() {
                    fs::read(entry.path()).unwrap()
                } else {
                    Vec::new()
                },
            )
        })
        .collect()
}

/// The rows of each table of the device database as the Kobo reads them when it leaves
/// USB mode: the database with its `-wal` and `-journal` files, after the recovery of
/// SQLite. The read runs on a copy, so the device files stay as they are. The database
/// must pass `PRAGMA integrity_check`.
pub(crate) fn kobo_state(device: &KoboDevice) -> Vec<String> {
    let copy = tempfile::tempdir().unwrap();
    let database = device.database();
    for suffix in ["", "-wal", "-journal"] {
        let mut from = database.clone().into_os_string();
        from.push(suffix);
        if Path::new(&from).exists() {
            fs::copy(
                &from,
                copy.path().join(format!("KoboReader.sqlite{suffix}")),
            )
            .unwrap();
        }
    }
    let conn = Connection::open(copy.path().join("KoboReader.sqlite")).unwrap();
    let check: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .unwrap();
    assert_eq!(check, "ok");
    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut rows = Vec::new();
    for table in tables {
        let mut stmt = conn.prepare(&format!("SELECT * FROM \"{table}\"")).unwrap();
        let columns = stmt.column_count();
        let mut found: Vec<String> = stmt
            .query_map([], |r| {
                let values: Vec<String> = (0..columns)
                    .map(|i| format!("{:?}", r.get_ref(i).unwrap()))
                    .collect();
                Ok(format!("{table}: {}", values.join(" | ")))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        found.sort();
        rows.extend(found);
    }
    rows
}

/// Runs `change` on the device database in WAL mode and leaves the change in a `-wal`
/// file beside the database, as a Kobo that left USB mode without a clean close does: the
/// database file does not hold the change yet.
pub(crate) fn change_in_wal(device: &KoboDevice, change: &str) {
    let scratch = tempfile::tempdir().unwrap();
    let copy = scratch.path().join("KoboReader.sqlite");
    fs::copy(device.database(), &copy).unwrap();
    let conn = Connection::open(&copy).unwrap();
    conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get::<_, String>(0))
        .unwrap();
    conn.pragma_update(None, "wal_autocheckpoint", 0).unwrap();
    conn.execute_batch(change).unwrap();
    // The files while the connection is open: the change is in the `-wal` file only.
    fs::copy(&copy, device.database()).unwrap();
    fs::copy(
        scratch.path().join("KoboReader.sqlite-wal"),
        device.database().with_extension("sqlite-wal"),
    )
    .unwrap();
    assert!(
        fs::metadata(device.database().with_extension("sqlite-wal"))
            .unwrap()
            .len()
            > 0
    );
    drop(conn);
}
