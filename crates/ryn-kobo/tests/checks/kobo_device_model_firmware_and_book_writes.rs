use std::fs;

use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_kobo::{DeviceVersion, KoboDevice, detect, model_name, product_id, same_content};

fn m04_device(books: &[KoboBook]) -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), books);
    let device = detect(root.path()).remove(0);
    (root, device)
}

fn m04_names(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn mut_product_id_finds_the_model_by_its_name() {
    assert_eq!(product_id("Kobo Libra Colour"), Some(390));
    assert_eq!(product_id("Kobo Touch A/B"), Some(310));
    assert_eq!(product_id("Kobo Aura H2O Edition 2"), Some(374));
    assert_eq!(product_id("Kobo Unknown Model"), None);
    assert_eq!(product_id(""), None);
    for id in [310, 371, 386, 393] {
        assert_eq!(product_id(model_name(id).unwrap()), Some(id), "{id}");
    }
}

#[test]
fn mut_the_firmware_needs_six_fields_and_a_numeric_version() {
    let (_root, device) = m04_device(&[]);
    let file = device.mount.join(".kobo/version");
    fs::write(&file, "N1234567890123,4.9.77,4.45.23792\n").unwrap();
    assert_eq!(
        device.version(),
        Some(DeviceVersion {
            product_id: None,
            firmware: None
        })
    );
    fs::write(
        &file,
        "N1234567890123,4.9.77,beta,4.9.77,4.9.77,00000000-0000-0000-0000-000000000390\n",
    )
    .unwrap();
    let version = device.version().unwrap();
    assert_eq!(version.product_id, Some(390));
    assert_eq!(version.firmware, None);
}

#[test]
fn mut_a_database_that_fails_its_first_read_still_opens_read_only() {
    // The read-write connection fails at its first read. The fallback is the read-only
    // connection, which opens without a read; the error comes at the first query.
    let root = tempfile::tempdir().unwrap();
    let kobo = root.path().join("KOBOeReader/.kobo");
    fs::create_dir_all(&kobo).unwrap();
    fs::write(
        kobo.join("KoboReader.sqlite"),
        "This is not a database. ".repeat(100),
    )
    .unwrap();
    let device = detect(root.path()).remove(0);
    assert!(device.open_for_reading().is_ok());
    assert!(device.read_books().is_err());
}

#[test]
fn mut_book_rows_keep_the_attribution_and_drop_zero_times() {
    let mut dune = KoboBook::new("Books/Dune.epub", "Dune", "Frank Herbert");
    dune.read_status = 1;
    dune.percent_read = 10;
    let anonymous = KoboBook::new("Books/Anonymous.epub", "Anonymous", "");
    let (_root, device) = m04_device(&[dune, anonymous]);
    let books = device.read_books().unwrap();
    assert_eq!(books.len(), 2);
    let dune = books.iter().find(|b| b.title == "Dune").unwrap();
    assert_eq!(dune.attribution.as_deref(), Some("Frank Herbert"));
    let anonymous = books.iter().find(|b| b.title == "Anonymous").unwrap();
    assert_eq!(anonymous.attribution, None);
    assert_eq!(anonymous.time_spent_seconds, None);
    assert_eq!(anonymous.rest_estimate_seconds, None);
}

#[test]
fn mut_contains_is_true_only_for_a_file_that_is_there() {
    let (_root, device) = m04_device(&[KoboBook::new("Books/Dune.epub", "Dune", "F")]);
    assert!(device.contains("Books/Dune.epub"));
    assert!(!device.contains("Books/Missing.epub"));
    assert!(!device.contains("Books"));
}

#[test]
fn mut_write_book_writes_new_and_changed_bytes_only() {
    let (_root, device) = m04_device(&[]);
    let path = "Books/A - B.kepub.epub";
    assert!(device.write_book(b"first", path).unwrap());
    assert_eq!(fs::read(device.mount.join(path)).unwrap(), b"first");
    assert!(!device.write_book(b"first", path).unwrap());
    assert!(device.write_book(b"second", path).unwrap());
    assert_eq!(fs::read(device.mount.join(path)).unwrap(), b"second");
    assert_eq!(m04_names(&device.mount.join("Books")), ["A - B.kepub.epub"]);
}

#[test]
fn mut_write_book_refuses_a_path_outside_the_device() {
    let (root, device) = m04_device(&[]);
    assert!(device.write_book(b"kepub", "../escape.kepub.epub").is_err());
    assert!(!root.path().join("escape.kepub.epub").exists());
}

#[test]
fn mut_copy_book_refuses_paths_that_are_not_device_paths() {
    let (root, device) = m04_device(&[]);
    let source = root.path().join("source.epub");
    fs::write(&source, b"epub bytes").unwrap();
    for bad in [
        "Books/../escape.epub",
        "Books//Dune.epub",
        ".hidden.epub",
        "Books/",
        "",
    ] {
        assert!(device.copy_book(&source, bad).is_err(), "{bad:?}");
    }
    assert!(!device.mount.join("escape.epub").exists());
    assert!(!device.mount.join(".hidden.epub").exists());
    assert!(!device.mount.join("Books/Dune.epub").exists());
    assert!(device.copy_book(&source, "Books/Dune.epub").unwrap());
}

#[test]
fn mut_a_changed_source_replaces_the_book_on_the_device() {
    let (root, device) = m04_device(&[]);
    let source = root.path().join("source.epub");
    let path = "Books/Dune.epub";
    fs::write(&source, b"first version").unwrap();
    assert!(device.copy_book(&source, path).unwrap());
    fs::write(&source, b"other version").unwrap();
    assert!(device.copy_book(&source, path).unwrap());
    assert_eq!(fs::read(device.mount.join(path)).unwrap(), b"other version");
    fs::write(&source, b"a longer third version").unwrap();
    assert!(device.copy_book(&source, path).unwrap());
    assert_eq!(
        fs::read(device.mount.join(path)).unwrap(),
        b"a longer third version"
    );
    assert!(!device.copy_book(&source, path).unwrap());
    let other = root.path().join("other.epub");
    fs::write(&other, b"a longer third versioN").unwrap();
    assert!(!same_content(&source, &other).unwrap());
    assert!(same_content(&source, &device.mount.join(path)).unwrap());
    assert!(same_content(&source, &root.path().join("missing.epub")).is_err());
}

#[test]
fn mut_a_stale_partial_copy_does_not_stay_behind() {
    // An interrupted copy left its temporary file: its name holds the ID of a process that
    // no longer runs (above the limit of Linux and macOS). The next copy to the folder
    // removes it.
    let (root, device) = m04_device(&[]);
    let source = root.path().join("source.epub");
    fs::write(&source, b"epub bytes").unwrap();
    let books = device.mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    fs::write(
        books.join(".Dune.epub.99999999-1a.tmp"),
        b"left by an interrupted copy",
    )
    .unwrap();
    assert!(device.copy_book(&source, "Books/Dune.epub").unwrap());
    assert_eq!(m04_names(&books), ["Dune.epub"]);
    assert_eq!(fs::read(books.join("Dune.epub")).unwrap(), b"epub bytes");
}

#[test]
fn mut_a_file_title_drops_only_book_extensions() {
    let (_root, device) = m04_device(&[]);
    let books = device.mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    fs::write(books.join("Dune.v2.epub"), b"epub").unwrap();
    fs::write(books.join("Emma.kepub.epub"), b"epub").unwrap();
    let listed = device.list_books().unwrap();
    let title = |path: &str| {
        listed
            .iter()
            .find(|b| b.path == path)
            .map(|b| b.title.clone())
            .unwrap()
    };
    assert_eq!(title("Books/Dune.v2.epub"), "Dune.v2");
    assert_eq!(title("Books/Emma.kepub.epub"), "Emma");
}

/// A link on the device to a file of the Mac with the same bytes is no copy of the book: the
/// comparison does not follow a link on the device (`docs/security.md`).
#[cfg(unix)]
#[test]
fn sec_a_link_on_the_device_is_never_the_same_content() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source.epub");
    fs::write(&source, b"a book").unwrap();
    let device_book = root.path().join("device.epub");
    std::os::unix::fs::symlink(&source, &device_book).unwrap();
    assert!(!same_content(&source, &device_book).unwrap());
}
