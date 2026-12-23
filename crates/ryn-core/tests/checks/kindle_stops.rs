#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{BookId, SyncChoices, SyncDirection};
use ryn_device::journal::{FileChange, JOURNAL, temp_of};
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "documents/Dune - Frank Herbert.mobi";
const DUNE_MBP: &str = "documents/Dune - Frank Herbert.mbp";

fn kindle(env: &Env) -> PathBuf {
    env.paths.mount_roots[0].join("Kindle")
}

fn synced_kindle(env: &Env) -> ryn_api::LibraryId {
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
    lib
}

fn backups(env: &Env) -> PathBuf {
    env.paths.app_support.join("kobo-backups")
}

fn journals(env: &Env) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(backups(env)) else {
        return Vec::new();
    };
    entries
        .map(|e| e.unwrap().path().join(JOURNAL))
        .filter(|p| p.exists())
        .collect()
}

fn stopped_sync(env: &Env, mount: &Path) -> Vec<u8> {
    let mbp = mount.join(DUNE_MBP);
    let before = fs::read(&mbp).unwrap();
    let changes = [
        FileChange {
            path: DUNE_MBP.into(),
            temp: temp_of(DUNE_MBP),
            old: Some(before.clone()),
            new: b"new state".to_vec(),
        },
        FileChange {
            path: "system/collections.json".into(),
            temp: temp_of("system/collections.json"),
            old: None,
            new: b"{}".to_vec(),
        },
    ];
    let backup = backups(env).join("2026-11-03T09-30-00Z-kindle");
    ryn_device::journal::begin(mount, &backup, &changes).unwrap();
    fs::write(&mbp, b"new state").unwrap();
    fs::write(mount.join("system/.collections.json.partial"), b"{").unwrap();
    before
}

#[test]
fn a_sync_whose_collections_write_fails_after_an_mbp_write_leaves_both_as_before() {
    let env = Env::new();
    let lib = synced_kindle(&env);
    let mount = kindle(&env);
    env.core.record_progress(&lib, DUNE, 80.0).unwrap();
    for old in env.core.book(&lib, DUNE).unwrap().row.shelves {
        env.core.set_shelf(&lib, DUNE, &old, false).unwrap();
    }
    env.core.set_shelf(&lib, DUNE, "Favourites", true).unwrap();
    let mbp = mount.join(DUNE_MBP);
    let before = fs::read(&mbp).unwrap();
    // A folder in the place of the temporary file makes the write of the collections fail, after
    // the write of the `.mbp` file.
    let stuck = mount.join("system/.collections.json.partial");
    fs::create_dir_all(stuck.join("stuck")).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::ToDevice)
        .unwrap();
    let result = env.core.apply_device_sync(
        &lib,
        preview.id,
        &SyncChoices {
            merge: true,
            unchecked: Vec::new(),
        },
    );
    assert!(result.is_err(), "{result:?}");
    assert_eq!(fs::read(&mbp).unwrap(), before);
    assert!(!mount.join("system/collections.json").exists());
    assert!(!mount.join(temp_of(DUNE_MBP)).exists());
    assert!(journals(&env).is_empty());

    fs::remove_dir_all(&stuck).unwrap();
    env.sync_at(&lib, &mount, SyncDirection::ToDevice);
    assert_ne!(fs::read(&mbp).unwrap(), before);
    assert!(mount.join("system/collections.json").is_file());
    assert!(journals(&env).is_empty());
}

#[test]
fn an_unfinished_journal_puts_the_files_back_at_the_next_sync() {
    let env = Env::new();
    let lib = synced_kindle(&env);
    let mount = kindle(&env);
    let before = stopped_sync(&env, &mount);
    env.core
        .preview_device_sync(&lib, &mount, SyncDirection::ToDevice)
        .unwrap();
    assert_eq!(fs::read(mount.join(DUNE_MBP)).unwrap(), before);
    assert!(!mount.join("system/collections.json").exists());
    assert!(!mount.join("system/.collections.json.partial").exists());
    assert!(journals(&env).is_empty());
}

#[test]
fn a_finished_journal_only_goes_at_the_next_sync() {
    let env = Env::new();
    let lib = synced_kindle(&env);
    let mount = kindle(&env);
    stopped_sync(&env, &mount);
    fs::write(mount.join("system/collections.json"), b"{}").unwrap();
    fs::remove_file(mount.join("system/.collections.json.partial")).unwrap();
    env.core
        .preview_device_sync(&lib, &mount, SyncDirection::ToDevice)
        .unwrap();
    assert_eq!(fs::read(mount.join(DUNE_MBP)).unwrap(), b"new state");
    assert_eq!(
        fs::read(mount.join("system/collections.json")).unwrap(),
        b"{}"
    );
    assert!(journals(&env).is_empty());
}

#[test]
fn the_next_start_puts_a_stopped_sync_back() {
    let mut env = Env::new();
    synced_kindle(&env);
    let mount = kindle(&env);
    let before = stopped_sync(&env, &mount);
    env.restart();
    assert_eq!(fs::read(mount.join(DUNE_MBP)).unwrap(), before);
    assert!(!mount.join("system/collections.json").exists());
    assert!(!mount.join("system/.collections.json.partial").exists());
    assert!(journals(&env).is_empty());
    assert!(
        backups(&env)
            .join("2026-11-03T09-30-00Z-kindle")
            .join(DUNE_MBP)
            .is_file()
    );
}
