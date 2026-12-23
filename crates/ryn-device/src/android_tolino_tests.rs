use super::*;

fn device_xml(class: &str, version: &str) -> String {
    format!(
        "<?xml version=\"1.0\"?>\n<adept:deviceInfo xmlns:adept=\"http://ns.adobe.com/adept\">\n  \
         <adept:deviceClass>{class}</adept:deviceClass>\n  \
         <adept:deviceSerial>A1B2C3</adept:deviceSerial>\n  \
         <adept:deviceName>{class}</adept:deviceName>\n  \
         <adept:deviceType>mobile</adept:deviceType>\n  \
         <adept:version name=\"tolino\" value=\"{version}\"/>\n  \
         <adept:fingerprint>abc=</adept:fingerprint>\n</adept:deviceInfo>\n"
    )
}

fn write_device_xml(mount: &Path, text: &str) {
    let folder = mount.join(".adobe-digital-editions");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("device.xml"), text).unwrap();
}

#[test]
fn a_folder_with_the_tolino_app_folder_is_an_android_tolino() {
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("tolino");
    std::fs::create_dir_all(mount.join(".tolino/cover_images")).unwrap();
    assert!(is_android_tolino(&mount));
    assert_eq!(
        detect_in(&[dir.path().to_owned()]),
        [AndroidTolino {
            mount: mount.clone(),
            name: "tolino".into(),
            firmware: None,
        }]
    );
}

#[test]
fn a_device_description_of_class_tolino_makes_an_android_tolino_with_its_firmware() {
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("TOLINO");
    write_device_xml(&mount, &device_xml("tolino", "16.2.2"));
    assert!(is_android_tolino(&mount));
    let found = detect_in(&[dir.path().to_owned()]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "TOLINO");
    assert_eq!(found[0].firmware.as_deref(), Some("16.2.2"));

    let other = dir.path().join("PHONE");
    write_device_xml(&other, &device_xml("mobile", "1.0"));
    assert!(!is_android_tolino(&other));
}

#[test]
fn a_tolino_with_the_kobo_folder_is_a_kobo() {
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("eReader");
    std::fs::create_dir_all(mount.join(".kobo")).unwrap();
    std::fs::write(mount.join(".kobo/KoboReader.sqlite"), b"").unwrap();
    std::fs::create_dir_all(mount.join(".tolino")).unwrap();
    write_device_xml(&mount, &device_xml("tolino", "5.18.279364"));
    assert!(!is_android_tolino(&mount));
    assert_eq!(detect_in(&[dir.path().to_owned()]), []);
}

#[test]
fn a_damaged_or_huge_device_description_is_no_tolino() {
    let dir = tempfile::tempdir().unwrap();
    let damaged = dir.path().join("A");
    write_device_xml(&damaged, "<adept:deviceInfo><adept:deviceClass>tolino");
    assert!(!is_android_tolino(&damaged));
    let huge = dir.path().join("B");
    let padding = " ".repeat(MAX_DEVICE_XML as usize);
    write_device_xml(
        &huge,
        &format!("{padding}{}", device_xml("tolino", "16.2.2")),
    );
    assert!(!is_android_tolino(&huge));
    #[cfg(unix)]
    {
        let good = dir.path().join("good.xml");
        std::fs::write(&good, device_xml("tolino", "16.2.2")).unwrap();
        let linked = dir.path().join("C");
        let folder = linked.join(".adobe-digital-editions");
        std::fs::create_dir_all(&folder).unwrap();
        std::os::unix::fs::symlink(&good, folder.join("device.xml")).unwrap();
        assert!(!is_android_tolino(&linked));
    }
    let drive = dir.path().join("USB");
    std::fs::create_dir_all(drive.join("Books")).unwrap();
    assert!(!is_android_tolino(&drive));
    assert_eq!(detect_in(&[dir.path().to_owned()]), []);
}

fn tolino_at(mount: &Path, firmware: Option<&str>) -> AndroidTolino {
    std::fs::create_dir_all(mount.join(".tolino")).unwrap();
    AndroidTolino {
        mount: mount.to_owned(),
        name: "tolino".into(),
        firmware: firmware.map(str::to_owned),
    }
}

#[test]
fn the_firmware_tells_if_a_folder_of_books_makes_a_collection() {
    let dir = tempfile::tempdir().unwrap();
    let at = |firmware| tolino_at(dir.path(), firmware).takes_shelves();
    assert_eq!(at(None), None);
    assert_eq!(at(Some("1.8.1")), Some(false));
    assert_eq!(at(Some("1.8.2")), Some(true));
    assert_eq!(at(Some("1.9")), Some(true));
    assert_eq!(at(Some("16.2.2")), Some(true));
    assert_eq!(at(Some("1.6.0")), Some(false));
    assert_eq!(at(Some("16.2.2-beta")), None);
}

#[test]
fn the_books_are_the_files_of_the_searched_folders_and_of_the_root() {
    let dir = tempfile::tempdir().unwrap();
    let tolino = tolino_at(dir.path(), Some("16.2.2"));
    for file in [
        "Loose.epub",
        "notes.txt",
        "Books/A.epub",
        "Books/Sci-Fi/B.PDF",
        "Books/.hidden/C.epub",
        "Books/$trash/D.epub",
        "Books/._A.epub",
        "Books/cover.jpg",
        "Downloads/E.txt",
        "Digital Editions/F.epub",
        "Other/G.epub",
        ".tolino/epub/H.epub",
        ".readwyn/device-id",
    ] {
        let path = dir.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }
    assert_eq!(
        tolino.book_paths(),
        [
            "Books/A.epub",
            "Books/Sci-Fi/B.PDF",
            "Digital Editions/F.epub",
            "Downloads/E.txt",
            "Loose.epub",
        ]
    );
}

#[test]
fn a_book_goes_into_books_through_a_temporary_name_and_the_same_bytes_write_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let tolino = tolino_at(dir.path(), Some("16.2.2"));
    let mut finder = FileFinder::new();
    let path = "Books/Sci-Fi/Pierce Brown - Red Rising.epub";
    assert!(tolino.write_book_with(b"book", path, &mut finder).unwrap());
    assert_eq!(std::fs::read(dir.path().join(path)).unwrap(), b"book");
    assert!(!tolino.write_book_with(b"book", path, &mut finder).unwrap());
    assert!(
        tolino
            .write_book_with(b"book 2", path, &mut finder)
            .unwrap()
    );
    assert_eq!(std::fs::read(dir.path().join(path)).unwrap(), b"book 2");
    let names: Vec<_> = std::fs::read_dir(dir.path().join("Books/Sci-Fi"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names.len(), 1, "no temporary file stays: {names:?}");
    for outside in [
        "Loose.epub",
        "Downloads/A.epub",
        "../A.epub",
        ".tolino/A.epub",
    ] {
        assert!(
            tolino.write_book_with(b"x", outside, &mut finder).is_err(),
            "{outside}"
        );
    }
}

#[test]
fn a_removal_deletes_the_book_file() {
    let dir = tempfile::tempdir().unwrap();
    let tolino = tolino_at(dir.path(), None);
    std::fs::create_dir_all(dir.path().join("Books")).unwrap();
    std::fs::write(dir.path().join("Books/A.epub"), b"x").unwrap();
    assert!(tolino.remove_book("Books/A.epub").unwrap());
    assert!(!dir.path().join("Books/A.epub").exists());
    assert!(!tolino.remove_book("Books/A.epub").unwrap());
    assert!(!tolino.remove_book("../A.epub").unwrap());
}

#[test]
fn a_shelf_gives_a_folder_that_makes_a_collection() {
    assert_eq!(shelf_folder("Sci-Fi").as_deref(), Some("Sci-Fi"));
    assert_eq!(shelf_folder("A/B").as_deref(), Some("A_B"));
    assert_eq!(shelf_folder(".hidden").as_deref(), Some("hidden"));
    assert_eq!(shelf_folder("$x").as_deref(), Some("x"));
    assert_eq!(shelf_folder("books"), None);
    assert_eq!(shelf_folder("Preinstalled"), None);
    assert_eq!(shelf_folder("..."), None);
    assert_eq!(
        device_path(
            "Red Rising",
            &["Pierce Brown".into()],
            "epub",
            Some("Sci-Fi")
        ),
        "Books/Sci-Fi/Pierce Brown - Red Rising.epub"
    );
    assert_eq!(
        device_path("Emma", &[], "txt", None),
        "Books/Unknown - Emma.txt"
    );
}

#[test]
fn notes_txt_is_read_and_a_missing_file_gives_no_entries() {
    let dir = tempfile::tempdir().unwrap();
    let tolino = tolino_at(dir.path(), None);
    assert_eq!(tolino.notes_checked().unwrap(), notes::Notes::default());
    std::fs::write(
        dir.path().join("notes.txt"),
        "Emma (Austen, Jane)\nHighlight\u{a0}on page\u{a0}3: \n\"Text.\"\nAdded on\u{a0}01/02/2026 | 9:05\n\n-----------------------------------\n\n",
    )
    .unwrap();
    assert_eq!(tolino.notes_checked().unwrap().entries.len(), 1);
}

const MOUNT_OF_THE_CHILD: &str = "RYN_DEVICE_NESTED_XML";

#[test]
fn nested_device_description_in_a_child() {
    if let Some(mount) = std::env::var_os(MOUNT_OF_THE_CHILD) {
        assert!(!is_android_tolino(Path::new(&mount)));
    }
}

#[test]
fn sec_a_device_description_of_21000_nested_elements_is_no_tolino() {
    let dir = tempfile::tempdir().unwrap();
    write_device_xml(dir.path(), &"<a>".repeat(21_000));
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "android_tolino::tests::nested_device_description_in_a_child",
            "--nocapture",
        ])
        .env(MOUNT_OF_THE_CHILD, dir.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{}: {stdout}{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_tolino_on_a_drive_outside_the_mount_roots_is_found_with_the_label_of_the_drive() {
    let dir = tempfile::tempdir().unwrap();
    let drive = |letter: &str, label: Option<&str>| {
        let path = dir.path().join(letter);
        std::fs::create_dir_all(path.join(".tolino")).unwrap();
        Mount {
            path,
            label: label.map(str::to_owned),
        }
    };
    drives::TEST_DRIVES.set(vec![drive("E", Some("SHINE")), drive("F", None)]);
    let found: Vec<(PathBuf, String)> = detect_in(&[])
        .into_iter()
        .map(|tolino| (tolino.mount, tolino.name))
        .collect();
    assert_eq!(
        found,
        [
            (dir.path().join("E"), "SHINE".to_owned()),
            (dir.path().join("F"), "tolino".to_owned()),
        ]
    );
}
