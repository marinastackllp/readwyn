use super::*;

#[test]
fn sec_kindle_check_ignores_paths_outside_the_device() {
    let base = std::env::temp_dir().join(format!(
        "ryn-sec-s38-3-{}-kindle-check-dotdot",
        std::process::id()
    ));
    let mount = base.join("Volumes").join("Kindle");
    let app = base.join("app");
    let backups = app.join("kobo-backups");
    let root = base.join("copies").join("x").join("Kindle");
    fs::create_dir_all(&mount).unwrap();
    fs::create_dir_all(&app).unwrap();
    fs::create_dir_all(&root).unwrap();

    // A local file outside the device, and a file of the app folder of the same name.
    let outside = base.join("secret.txt");
    fs::write(&outside, b"another local file").unwrap();
    let app_file = app.join("secret.txt");
    fs::write(&app_file, b"app data").unwrap();

    let mut copy = DeviceCopy {
        mount: mount.clone(),
        root,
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
    let changes = vec![(
        "../../secret.txt".to_owned(),
        Some(b"server bytes".to_vec()),
    )];
    let _ = copy.check_and_back_up_kindle(&changes);

    let after = fs::read(&app_file).unwrap();
    assert_eq!(
        after,
        b"app data".to_vec(),
        "the Kindle check read {} (outside the device) and wrote it to {} (outside the backup folder)",
        outside.display(),
        app_file.display()
    );
    assert!(
        copy.backup().is_none(),
        "a path with '..' made a backup: {:?}",
        copy.backup()
    );
}
