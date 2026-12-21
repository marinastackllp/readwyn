use super::*;

#[test]
fn sec_kindle_backup_skips_paths_outside_the_device() {
    let base = std::env::temp_dir().join(format!(
        "ryn-client-sec-s40-2-{}-kindle-backup",
        std::process::id()
    ));
    // A run before this one can leave its files.
    let _ = fs::remove_dir_all(&base);
    let mount = base.join("mount").join("Kindle");
    let outside = base.join("mount").join("outside");
    let backups = base.join("backups");
    let copies = base.join("copies").join("copy");
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::create_dir_all(&backups).unwrap();
    fs::create_dir_all(copies.join("Kindle")).unwrap();
    let secret = outside.join("secret.json");
    fs::write(&secret, b"a file of this Mac, not of the device").unwrap();
    let absolute = base.join("absolute.json");
    fs::write(&absolute, b"another file of this Mac").unwrap();

    let mut copy = DeviceCopy {
        mount: mount.clone(),
        root: copies.join("Kindle"),
        card: None,
        on_card: false,
        hashes: BTreeMap::new(),
        server: None,
        backups: backups.clone(),
        backup: None,
        kindle: true,
        empty: Default::default(),
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    };
    let changes: Vec<(String, Option<Vec<u8>>)> = vec![
        ("../outside/secret.json".to_owned(), Some(b"new".to_vec())),
        (
            absolute.to_string_lossy().into_owned(),
            Some(b"new".to_vec()),
        ),
    ];
    let _ = copy.check_and_back_up_kindle(&changes);

    // The files of the backup go into a staging folder in `backups/`; "../outside/secret.json"
    // under it escapes to `backups/outside/secret.json`.
    let escaped = backups.join("outside").join("secret.json");
    assert!(
        !escaped.exists(),
        "the backup of a path with '..' was written outside its folder: {}",
        escaped.display()
    );
    assert!(
        copy.backup.is_none(),
        "a file outside the device was read and backed up: {:?}",
        copy.backup
    );
    drop(copy);
}
