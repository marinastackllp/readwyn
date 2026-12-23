//! A restore of a backup of an e-reader that fails keeps that backup, also the oldest of the
//! backups that the prune keeps: the user can try again (`docs/storage.md`, "kobo-backups/").

#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rusqlite::Connection;
use ryn_api::SyncDirection;
use ryn_api::calls::*;
use ryn_device::backups::{KEEP_BACKUPS, device_suffix};
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_fixtures::mtp::{self as fixtures, Band};
use ryn_mtp::testing::{Rules, VirtualBus, VirtualDevice};
use support::Env;

const CLIPPINGS: &str = "documents/My Clippings.txt";
/// The place of the test device on the bus.
const PLACE: u64 = 1;

/// As many backups as the prune keeps of the e-reader at `mount`, of the kind `kind`. `fill`
/// writes the files of each backup into its folder. Gives the folder of the oldest one.
fn backups_up_to_the_limit(env: &Env, mount: &Path, kind: &str, fill: impl Fn(&Path)) -> PathBuf {
    let id = ryn_device::identity::read_device_id(mount).expect("the sync wrote the ID");
    let suffix = device_suffix(kind, Some(&id));
    let root = env.paths.app_support.join("kobo-backups");
    let folder = |minute: usize| root.join(format!("2020-01-01T10-{minute:02}-00Z{suffix}"));
    for minute in 0..KEEP_BACKUPS {
        fs::create_dir_all(folder(minute)).unwrap();
        fill(&folder(minute));
    }
    folder(0)
}

fn name_of(folder: &Path) -> String {
    folder.file_name().unwrap().to_string_lossy().into_owned()
}

/// The percent read of the book on the Kobo.
fn kobo_percent(database: &Path) -> i64 {
    Connection::open(database)
        .unwrap()
        .query_row(
            "SELECT ___PercentRead FROM content WHERE ContentType = 6",
            [],
            |r| r.get(0),
        )
        .unwrap()
}

/// Another program holds the database of the Kobo, so the restore fails after it made its
/// new backup.
#[test]
fn a_failed_restore_of_the_oldest_kobo_backup_keeps_it() {
    let env = Env::new();
    let lib = env.imported();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
    write_device(&env.kobo(), &[book]);
    let database = env.kobo().join(".kobo/KoboReader.sqlite");
    let set_percent = |conn: &Connection, percent: i64| {
        conn.execute(
            "UPDATE content SET ___PercentRead = ?1 WHERE ContentType = 6",
            [percent],
        )
        .unwrap();
    };
    set_percent(&Connection::open(&database).unwrap(), 30);
    env.sync_at(&lib, &env.kobo(), SyncDirection::FromDevice);
    let oldest = backups_up_to_the_limit(&env, &env.kobo(), "", |folder| {
        fs::copy(&database, folder.join("KoboReader.sqlite")).unwrap();
    });

    let other = Connection::open(&database).unwrap();
    other
        .query_row("PRAGMA journal_mode = WAL", [], |r| r.get::<_, String>(0))
        .unwrap();
    set_percent(&other, 80);
    other
        .execute_batch("BEGIN; SELECT count(*) FROM content;")
        .unwrap();
    env.core
        .restore_device_backup(&env.kobo(), &name_of(&oldest))
        .unwrap_err();
    drop(other);
    assert_eq!(kobo_percent(&database), 80, "the Kobo keeps its database");
    assert!(
        oldest.join("KoboReader.sqlite").is_file(),
        "the failed restore removed the backup that it restores"
    );

    // The new try works.
    env.core
        .restore_device_backup(&env.kobo(), &name_of(&oldest))
        .unwrap();
    assert_eq!(kobo_percent(&database), 30);
}

/// The Kindle leaves while the restore writes to it over MTP: the restore has put the files
/// into the mirror, and the write-back fails.
#[test]
fn a_failed_restore_of_the_oldest_backup_of_an_mtp_kindle_keeps_it() {
    let env = Env::new();
    let lib = env.imported();
    let band = Band::Kindle5_17_1;
    let device = env.dir.path().join("mtp");
    fixtures::write_device(band, &device).unwrap();
    let kindle = || {
        let mut kindle = VirtualDevice::new(ryn_mtp::KINDLE, PLACE, "Kindle", device.clone());
        kindle.rules = Rules::new(band.hidden(), band.blocked_extensions());
        kindle
    };
    let bus = VirtualBus::new();
    bus.plug(kindle());
    env.core.use_mtp_bus(Arc::new(bus.clone()));
    let mount = env.core.detect_devices().unwrap().remove(0).mount_point;
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let oldest = backups_up_to_the_limit(&env, &mount, "-kindle", |folder| {
        fs::create_dir_all(folder.join("documents")).unwrap();
        fs::write(folder.join(CLIPPINGS), b"the clippings of the backup").unwrap();
    });
    let now = fs::read(device.join(CLIPPINGS)).unwrap();

    bus.unplug_at_next_write(PLACE);
    env.core
        .restore_device_backup(&mount, &name_of(&oldest))
        .unwrap_err();
    assert_eq!(fs::read(device.join(CLIPPINGS)).unwrap(), now);
    assert!(
        oldest.join(CLIPPINGS).is_file(),
        "the failed restore removed the backup that it restores"
    );

    // The Kindle connects again, and the new try works.
    assert!(env.core.detect_devices().unwrap().is_empty());
    bus.plug(kindle());
    let mount = env.core.detect_devices().unwrap().remove(0).mount_point;
    env.core
        .restore_device_backup(&mount, &name_of(&oldest))
        .unwrap();
    assert_eq!(
        fs::read(device.join(CLIPPINGS)).unwrap(),
        b"the clippings of the backup"
    );
}
