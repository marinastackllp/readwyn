use super::*;

#[test]
fn an_empty_backup_folder_does_not_count() {
    for inside in ["", "documents/Book.sdr"] {
        let root = tempfile::tempdir().unwrap();
        let backups = root.path().join("kobo-backups");
        let backup = |day: usize| {
            let folder = backups.join(format!("2026-10-{day:02}T00-00-00Z"));
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("KoboReader.sqlite"), b"db").unwrap();
            folder
        };
        let old: Vec<PathBuf> = (1..=KEEP_BACKUPS).map(backup).collect();
        fs::create_dir_all(backups.join("2026-10-28T00-00-00Z").join(inside)).unwrap();
        let keep = backup(29);
        prune_backups(&backups, "", &keep).unwrap();
        assert!(!old[0].exists(), "{inside:?}");
        assert!(old[1].is_dir() && keep.is_dir(), "{inside:?}");
    }
}

#[test]
fn a_staged_backup_takes_its_time_name_in_one_rename() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("kobo-backups");
    let at = ryn_api::Timestamp(1_795_000_000_000);
    let first = new_staging_folder(&backups).unwrap();
    assert!(
        first
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with('.')
    );
    fs::write(first.join("KoboReader.sqlite"), b"db").unwrap();
    let second = new_staging_folder(&backups).unwrap();
    fs::write(second.join("KoboReader.sqlite"), b"db").unwrap();
    let a = publish_backup(&backups, &first, at, "").unwrap();
    let b = publish_backup(&backups, &second, at, "").unwrap();
    assert_eq!(a, backups.join("2026-11-18T11-06-40Z"));
    assert_eq!(b, backups.join("2026-11-18T11-06-41Z"));
    assert!(!first.exists() && !second.exists());
    assert_eq!(fs::read(a.join("KoboReader.sqlite")).unwrap(), b"db");
}
