use super::*;

#[test]
fn each_folder_of_a_mount_root_is_a_volume_named_by_its_folder() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("KOBOeReader")).unwrap();
    let found = mounts(&[root.path().to_owned(), root.path().join("missing")]);
    let ours: Vec<&Mount> = found
        .iter()
        .filter(|m| m.path.starts_with(root.path()))
        .collect();
    assert_eq!(ours.len(), 1);
    assert_eq!(ours[0].path, root.path().join("KOBOeReader"));
    assert_eq!(ours[0].label.as_deref(), Some("KOBOeReader"));
}

#[test]
fn the_mask_of_the_logical_drives_gives_their_roots() {
    assert_eq!(
        drive_roots(0b1_0000_0101),
        vec![
            PathBuf::from("A:\\"),
            PathBuf::from("C:\\"),
            PathBuf::from("I:\\")
        ]
    );
    assert!(drive_roots(0).is_empty());
    assert_eq!(drive_roots(1 << 25), vec![PathBuf::from("Z:\\")]);
}

#[test]
fn a_path_on_the_drive_of_the_system_is_not_a_volume_of_its_own() {
    let system = Path::new(r"C:\Windows");
    assert!(on_drive_of(Path::new(r"c:\Users\me"), system));
    assert!(on_drive_of(Path::new(r"\\?\C:\x"), system));
    assert!(!on_drive_of(Path::new(r"E:\"), system));
    assert!(!on_drive_of(Path::new(r"\\nas\books"), system));
}

#[test]
fn an_empty_label_names_no_volume() {
    assert_eq!(label_name("  "), None);
    assert_eq!(label_name("KOBOeReader"), Some("KOBOeReader".to_owned()));
}

/// A removable drive can be a device; a fixed drive only if it is on the USB bus (a
/// Kobo or a Kindle whose media does not say "removable"); a drive of the network, a disc,
/// and a RAM disk never. The bus is asked only for a fixed drive.
#[test]
fn a_device_drive_is_removable_or_a_fixed_drive_on_usb() {
    let asked = std::cell::Cell::new(0);
    let usb = |on: bool| {
        let asked = &asked;
        move || {
            asked.set(asked.get() + 1);
            on
        }
    };
    assert!(is_device_drive(DRIVE_REMOVABLE, usb(false)));
    assert_eq!(asked.get(), 0, "a removable drive needs no question");
    assert!(is_device_drive(DRIVE_FIXED, usb(true)));
    assert!(!is_device_drive(DRIVE_FIXED, usb(false)));
    assert_eq!(asked.get(), 2);
    for other in [0, 1, 4, 5, 6] {
        assert!(!is_device_drive(other, usb(true)), "{other}");
    }
    assert_eq!(asked.get(), 2, "only a fixed drive is asked");
}
