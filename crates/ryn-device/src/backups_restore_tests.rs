use super::*;

const ID: &str = "1a2b3c4d-0000-4000-8000-000000000001";
const MBP: &str = "documents/Dune - Frank Herbert.mbp";
const COLLECTIONS: &str = "system/collections.json";

struct Setup {
    _root: tempfile::TempDir,
    mount: PathBuf,
    backups: PathBuf,
}

fn setup() -> Setup {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    crate::identity::write_device_id_at(&mount, ID).unwrap();
    fs::write(mount.join(MBP), b"the position of today").unwrap();
    fs::write(mount.join(COLLECTIONS), b"{\"today\": []}").unwrap();
    let backups = root.path().join("kobo-backups");
    let old = backups.join("2026-10-01T10-00-00Z-kindle.1a2b3c4d");
    fs::create_dir_all(old.join("documents")).unwrap();
    fs::create_dir_all(old.join("system")).unwrap();
    fs::write(old.join(MBP), b"the position of yesterday").unwrap();
    fs::write(old.join(COLLECTIONS), b"{\"today\": []}").unwrap();
    Setup {
        _root: root,
        mount,
        backups,
    }
}

#[test]
fn the_list_gives_the_backups_with_their_files_newest_first() {
    let s = setup();
    let newer = s.backups.join("2026-10-02T10-00-00Z");
    fs::create_dir_all(&newer).unwrap();
    fs::write(newer.join("KoboReader.sqlite"), b"db").unwrap();
    fs::write(newer.join(crate::journal::JOURNAL), b"{}").unwrap();
    fs::create_dir_all(s.backups.join("2026-10-03T10-00-00Z/documents")).unwrap();
    fs::create_dir_all(s.backups.join("notes")).unwrap();
    fs::write(s.backups.join("notes/a.txt"), b"x").unwrap();
    let list = list_backups(&s.backups).unwrap();
    let names: Vec<&str> = list.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "2026-10-02T10-00-00Z",
            "2026-10-01T10-00-00Z-kindle.1a2b3c4d"
        ]
    );
    assert_eq!(list[0].files, ["KoboReader.sqlite"]);
    assert_eq!(list[0].kind, "");
    assert_eq!(list[1].files, [MBP, COLLECTIONS]);
    assert_eq!(list[1].kind, "-kindle");
    assert_eq!(list[1].device.as_deref(), Some("1a2b3c4d"));
    assert_eq!(list[1].time, "2026-10-01T10-00-00Z");
    assert!(list_backups(&s.backups.join("missing")).unwrap().is_empty());
}

#[test]
fn a_restore_puts_the_files_back_and_backs_up_what_it_replaces() {
    let s = setup();
    let backup = list_backups(&s.backups).unwrap().remove(0);
    let at = ryn_api::Timestamp(1_795_000_000_000);
    let restored = restore_files(&backup, &s.mount, &s.backups, at, |_| false).unwrap();
    assert_eq!(restored.files, [MBP]);
    let saved = restored.backup.expect("a backup of the replaced file");
    assert_eq!(
        fs::read(s.mount.join(MBP)).unwrap(),
        b"the position of yesterday"
    );
    assert_eq!(
        saved.file_name().unwrap().to_string_lossy(),
        "2026-11-18T11-06-40Z-kindle.1a2b3c4d"
    );
    assert_eq!(fs::read(saved.join(MBP)).unwrap(), b"the position of today");
    assert!(!saved.join(COLLECTIONS).exists());
    assert!(!saved.join(crate::journal::JOURNAL).exists());
    assert_eq!(
        restore_files(&backup, &s.mount, &s.backups, at, |_| false).unwrap(),
        Restored::default()
    );
    let undo = list_backups(&s.backups)
        .unwrap()
        .into_iter()
        .find(|b| b.folder == saved)
        .unwrap();
    restore_files(&undo, &s.mount, &s.backups, at, |_| false).unwrap();
    assert_eq!(
        fs::read(s.mount.join(MBP)).unwrap(),
        b"the position of today"
    );
}

#[test]
fn a_restore_that_cannot_put_a_file_back_writes_nothing() {
    let s = setup();
    fs::remove_file(s.mount.join(COLLECTIONS)).unwrap();
    fs::create_dir_all(s.mount.join(COLLECTIONS)).unwrap();
    let backup = list_backups(&s.backups).unwrap().remove(0);
    let at = ryn_api::Timestamp(1_795_000_000_000);
    assert!(restore_files(&backup, &s.mount, &s.backups, at, |_| false).is_err());
    assert_eq!(
        fs::read(s.mount.join(MBP)).unwrap(),
        b"the position of today"
    );
    assert_eq!(list_backups(&s.backups).unwrap().len(), 1);
}

#[test]
fn a_restore_that_stops_goes_back_through_the_journal() {
    let s = setup();
    let backup = list_backups(&s.backups).unwrap().remove(0);
    let before = fs::read(s.mount.join(MBP)).unwrap();
    let mut changes = Vec::new();
    for path in &backup.files {
        let new = fs::read(backup.folder.join(path)).unwrap();
        let old = fs::read(s.mount.join(path)).ok();
        if old.as_deref() == Some(new.as_slice()) {
            continue;
        }
        changes.push(FileChange {
            path: path.clone(),
            temp: temp_of(path),
            old,
            new,
        });
    }
    changes.push(FileChange {
        path: "documents/My Clippings.txt".into(),
        temp: temp_of("documents/My Clippings.txt"),
        old: None,
        new: b"clippings".to_vec(),
    });
    let folder = s.backups.join("2026-11-18T11-06-40Z-kindle.1a2b3c4d");
    crate::journal::begin(&s.mount, &folder, &changes).unwrap();
    fs::write(s.mount.join(MBP), &changes[0].new).unwrap();
    crate::journal::recover(&s.backups, &s.mount).unwrap();
    assert_eq!(fs::read(s.mount.join(MBP)).unwrap(), before);
}

const DUNE: &str = "documents/Frank Herbert/Dune.sdr/Dune.mbp";

fn backup_with_a_file_of_a_removed_folder(s: &Setup) -> Backup {
    let old = s.backups.join("2026-10-01T10-00-00Z-kindle.1a2b3c4d");
    fs::create_dir_all(old.join(DUNE).parent().unwrap()).unwrap();
    fs::write(old.join(DUNE), b"the position in Dune").unwrap();
    list_backups(&s.backups).unwrap().remove(0)
}

#[test]
fn a_restore_makes_the_folders_that_went_from_the_e_reader() {
    let s = setup();
    let backup = backup_with_a_file_of_a_removed_folder(&s);
    let at = ryn_api::Timestamp(1_795_000_000_000);
    let restored = restore_files(&backup, &s.mount, &s.backups, at, |_| false).unwrap();
    assert_eq!(restored.files, [MBP, DUNE]);
    assert_eq!(
        fs::read(s.mount.join(DUNE)).unwrap(),
        b"the position in Dune"
    );
    assert_eq!(
        fs::read(s.mount.join(MBP)).unwrap(),
        b"the position of yesterday"
    );
}

#[test]
fn a_restore_that_fails_leaves_no_new_folder() {
    let s = setup();
    let backup = backup_with_a_file_of_a_removed_folder(&s);
    fs::write(s.mount.join(COLLECTIONS), b"{}").unwrap();
    fs::create_dir_all(s.mount.join(temp_of(COLLECTIONS)).join("stuck")).unwrap();
    let at = ryn_api::Timestamp(1_795_000_000_000);
    assert!(restore_files(&backup, &s.mount, &s.backups, at, |_| false).is_err());
    assert!(!s.mount.join("documents/Frank Herbert").exists());
}
