//! The restore of a backup of an e-reader: the files of the backup go back to the e-reader,
//! and the files that the restore replaces go to a new backup (`docs/storage.md`,
//! "kobo-backups/").

#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::PathBuf;

use rusqlite::Connection;
use ryn_api::calls::*;
use ryn_api::{BookId, DeviceKind, ErrorKind, SyncDirection};
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};
use ryn_fixtures::kobo::{KoboBook, write_device};
use support::Env;

const DUNE: BookId = BookId(1);
const PIRANESI: BookId = BookId(7);
const DUNE_PATH: &str = "documents/Dune - Frank Herbert.mobi";
const DUNE_MBP: &str = "documents/Dune - Frank Herbert.mbp";

fn kindle(env: &Env) -> PathBuf {
    env.paths.mount_roots[0].join("Kindle")
}

fn backups(env: &Env) -> PathBuf {
    env.paths.app_support.join("kobo-backups")
}

/// A Kindle with Dune at the middle of its text, which a sync from the Kindle registered,
/// and a sync to the Kindle that moved Dune to 80%: its backup holds the old `.mbp` file.
/// Gives the old `.mbp` file.
fn kindle_after_a_write(env: &Env) -> Vec<u8> {
    let lib = env.imported();
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 1)
        .unwrap()
        .spec;
    let mut dune = KindleBook::new(DUNE_PATH, spec, 0x00D0_0E01);
    let length = dune.html().len() as u32;
    dune.mbp = Some(kindle_mbp("Dune", dune.uid, length / 2, 1_790_000_000, &[]));
    write_kindle(&kindle(env), &[dune]);
    env.sync_at(&lib, &kindle(env), SyncDirection::FromDevice);
    let before = fs::read(kindle(env).join(DUNE_MBP)).unwrap();
    env.core.record_progress(&lib, DUNE, 80.0).unwrap();
    env.sync_at(&lib, &kindle(env), SyncDirection::ToDevice);
    assert_ne!(fs::read(kindle(env).join(DUNE_MBP)).unwrap(), before);
    before
}

#[test]
fn a_restore_puts_the_files_of_a_kindle_backup_back_and_can_be_undone() {
    let env = Env::new();
    let before = kindle_after_a_write(&env);
    let after = fs::read(kindle(&env).join(DUNE_MBP)).unwrap();
    let list = env.core.device_backups().unwrap();
    let backup = list
        .iter()
        .find(|b| b.files.iter().any(|f| f == DUNE_MBP))
        .expect("the backup of the sync");
    assert_eq!(backup.kind, DeviceKind::Kindle);
    let id = ryn_device::identity::read_device_id(&kindle(&env)).unwrap();
    assert_eq!(
        backup.device.as_deref(),
        Some(&id.replace('-', "")[..8].to_ascii_lowercase()[..])
    );

    let report = env
        .core
        .restore_device_backup(&kindle(&env), &backup.name)
        .unwrap();
    assert_eq!(fs::read(kindle(&env).join(DUNE_MBP)).unwrap(), before);
    assert!(report.files.iter().any(|f| f == DUNE_MBP), "{report:?}");
    let undo = report.backup.expect("a backup of the replaced files");

    // The new backup holds the files that the restore replaced: its restore undoes it.
    env.core
        .restore_device_backup(&kindle(&env), &undo)
        .unwrap();
    assert_eq!(fs::read(kindle(&env).join(DUNE_MBP)).unwrap(), after);
}

/// A restore never writes a file of `vocab.db` to a Kindle: the Kindle owns its words
/// (`docs/devices/kindle.md`, "My Words"). The other files of the backup go back.
#[test]
fn a_restore_of_a_kindle_backup_leaves_out_the_files_of_the_words() {
    let env = Env::new();
    let before = kindle_after_a_write(&env);
    let backup = env
        .core
        .device_backups()
        .unwrap()
        .into_iter()
        .find(|b| b.files.iter().any(|f| f == DUNE_MBP))
        .expect("the backup of the sync");
    let words = [
        "system/vocabulary/vocab.db",
        "system/vocabulary/vocab.db-journal",
        "system/vocabulary/vocab.db-wal",
    ];
    let folder = backups(&env).join(&backup.name);
    fs::create_dir_all(folder.join("system/vocabulary")).unwrap();
    for path in words {
        fs::write(folder.join(path), b"the words of the backup").unwrap();
    }
    let vocabulary = kindle(&env).join("system/vocabulary");
    fs::create_dir_all(&vocabulary).unwrap();
    fs::write(vocabulary.join("vocab.db"), b"the words of the Kindle").unwrap();

    let report = env
        .core
        .restore_device_backup(&kindle(&env), &backup.name)
        .unwrap();
    assert_eq!(fs::read(kindle(&env).join(DUNE_MBP)).unwrap(), before);
    assert_eq!(
        fs::read(vocabulary.join("vocab.db")).unwrap(),
        b"the words of the Kindle"
    );
    assert!(!vocabulary.join("vocab.db-journal").exists());
    assert!(!vocabulary.join("vocab.db-wal").exists());
    assert!(
        report.files.iter().all(|f| !words.contains(&f.as_str())),
        "{report:?}"
    );
    let mut left_out = report.left_out.clone();
    left_out.sort();
    assert_eq!(left_out, words, "{report:?}");
}

#[test]
fn a_restore_refuses_a_backup_of_another_device_or_kind_and_writes_nothing() {
    let env = Env::new();
    kindle_after_a_write(&env);
    let mbp = kindle(&env).join(DUNE_MBP);
    let now = fs::read(&mbp).unwrap();
    let count = fs::read_dir(backups(&env)).unwrap().count();

    // The backup of another Kindle.
    let other = backups(&env).join("2026-09-01T10-00-00Z-kindle.5e6f7a8b");
    fs::create_dir_all(other.join("documents")).unwrap();
    fs::write(other.join(DUNE_MBP), b"another Kindle").unwrap();
    // The backup of a Kobo.
    let kobo = backups(&env).join("2026-09-01T10-00-00Z.1a2b3c4d");
    fs::create_dir_all(&kobo).unwrap();
    fs::write(kobo.join("KoboReader.sqlite"), b"db").unwrap();

    for (name, reason) in [
        ("2026-09-01T10-00-00Z-kindle.5e6f7a8b", "another e-reader"),
        ("2026-09-01T10-00-00Z.1a2b3c4d", "another kind"),
        ("2026-09-01T10-00-00Z-kindle.00000000", "no backup"),
    ] {
        let error = env
            .core
            .restore_device_backup(&kindle(&env), name)
            .unwrap_err();
        assert!(error.message.contains(reason), "{name}: {error:?}");
    }
    let missing = env
        .core
        .restore_device_backup(&kindle(&env), "2026-09-01T10-00-00Z-kindle.00000000")
        .unwrap_err();
    assert_eq!(missing.kind, ErrorKind::NotFound);
    assert_eq!(fs::read(&mbp).unwrap(), now);
    assert_eq!(fs::read_dir(backups(&env)).unwrap().count(), count + 2);
}

/// The percent read of Piranesi on the Kobo.
fn kobo_percent(env: &Env) -> i64 {
    Connection::open(env.kobo().join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .query_row(
            "SELECT ___PercentRead FROM content WHERE ContentType = 6",
            [],
            |r| r.get(0),
        )
        .unwrap()
}

#[test]
fn a_restore_puts_a_kobo_backup_back_and_can_be_undone() {
    let env = Env::new();
    let lib = env.imported();
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 7)
        .unwrap()
        .spec;
    let mut book = KoboBook::new(
        "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub",
        "Piranesi",
        "Susanna Clarke",
    );
    book.read_status = 1;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    write_device(&env.kobo(), &[book]);
    Connection::open(env.kobo().join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .execute(
            "UPDATE content SET ___PercentRead = 30 WHERE ContentType = 6",
            [],
        )
        .unwrap();
    env.sync_at(&lib, &env.kobo(), SyncDirection::FromDevice);
    env.core.record_progress(&lib, PIRANESI, 80.0).unwrap();
    env.sync_at(&lib, &env.kobo(), SyncDirection::ToDevice);
    assert_eq!(kobo_percent(&env), 80);

    // The newest Kobo backup is the backup of the sync to the Kobo, and it names the Kobo.
    let backup = env
        .core
        .device_backups()
        .unwrap()
        .into_iter()
        .find(|b| b.kind == DeviceKind::Kobo)
        .expect("the backup of the sync");
    let id = ryn_device::identity::read_device_id(&env.kobo()).unwrap();
    assert_eq!(
        backup.device.as_deref(),
        Some(&id.replace('-', "")[..8].to_ascii_lowercase()[..])
    );

    let report = env
        .core
        .restore_device_backup(&env.kobo(), &backup.name)
        .unwrap();
    assert_eq!(kobo_percent(&env), 30);
    assert_eq!(report.files, [".kobo/KoboReader.sqlite"]);
    let undo = report.backup.expect("a backup of the replaced database");
    // The Kobo finds no `-wal`, `-shm`, or `-journal` file beside its database.
    let mut names: Vec<String> = fs::read_dir(env.kobo().join(".kobo"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("KoboReader.sqlite"))
        .collect();
    names.sort();
    assert_eq!(names, ["KoboReader.sqlite"]);

    // The new backup holds the database that the restore replaced: its restore undoes it.
    env.core.restore_device_backup(&env.kobo(), &undo).unwrap();
    assert_eq!(kobo_percent(&env), 80);
}
