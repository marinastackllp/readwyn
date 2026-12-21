use std::io::Write;

use super::*;

#[test]
fn a_new_temporary_file_takes_the_place_of_an_old_one_and_of_a_link() {
    let root = tempfile::tempdir().unwrap();
    let temp = root.path().join(".book.partial");
    let mut file = new_temp_file(&temp).unwrap();
    file.write_all(b"new").unwrap();
    drop(file);
    drop(new_temp_file(&temp).unwrap());
    assert_eq!(fs::read(&temp).unwrap(), b"");
    // The link part runs on macOS and Linux only.
    #[cfg(unix)]
    {
        let victim = root.path().join("victim");
        fs::write(&victim, b"keep").unwrap();
        fs::remove_file(&temp).unwrap();
        std::os::unix::fs::symlink(&victim, &temp).unwrap();
        let mut file = new_temp_file(&temp).unwrap();
        file.write_all(b"book").unwrap();
        drop(file);
        assert_eq!(fs::read(&victim).unwrap(), b"keep");
        assert_eq!(fs::read(&temp).unwrap(), b"book");
        assert!(!fs::symlink_metadata(&temp).unwrap().is_symlink());
    }
}

#[test]
fn a_folder_at_the_path_of_a_temporary_file_is_an_error_with_its_path() {
    let root = tempfile::tempdir().unwrap();
    let temp = root.path().join("folder");
    fs::create_dir(&temp).unwrap();
    let error = new_temp_file(&temp).unwrap_err();
    assert!(matches!(error, DeviceError::Io { path, .. } if path == temp));
}

/// The sync after a rename opens the file at its new name: a file that is not there is an
/// error with its path, and the sync never goes through a link at that name.
#[test]
fn the_sync_after_a_rename_opens_the_file_at_its_new_name() {
    let root = tempfile::tempdir().unwrap();
    let temp = root.path().join(".book.partial");
    let target = root.path().join("book.epub");
    fs::write(&temp, b"book").unwrap();
    commit(&temp, &target).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"book");
    sync_renamed(&target).unwrap();
    let gone = root.path().join("gone.epub");
    let error = sync_renamed(&gone).unwrap_err();
    assert!(matches!(error, DeviceError::Io { path, .. } if path == gone));
    // The link part runs on macOS and Linux only.
    #[cfg(unix)]
    {
        let link = root.path().join("link.epub");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let error = sync_renamed(&link).unwrap_err();
        assert!(matches!(error, DeviceError::Io { path, .. } if path == link));
    }
}

/// Another entry than a regular file gives `InvalidInput` on each system, and the checked
/// read gives no file for it: a folder (Windows refuses the open of a folder), and a link
/// (Unix refuses the open of a link).
#[test]
fn another_entry_than_a_file_is_invalid_input_and_no_file() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("collections.json");
    std::fs::create_dir(&folder).unwrap();
    let error = open_device_file(&folder).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(read_device_file_checked(&folder, 1024).unwrap().is_none());
    #[cfg(unix)]
    {
        let file = root.path().join("file");
        std::fs::write(&file, b"a").unwrap();
        let link = root.path().join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        let error = open_device_file(&link).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        assert!(read_device_file_checked(&link, 1024).unwrap().is_none());
    }
}

#[test]
fn a_numbered_path_has_the_number_before_the_extension() {
    assert_eq!(
        numbered_path("Books/Homer - The Odyssey.kepub.epub", 2),
        "Books/Homer - The Odyssey (2).kepub.epub"
    );
    assert_eq!(
        numbered_path("Books/Homer - The Odyssey.epub", 3),
        "Books/Homer - The Odyssey (3).epub"
    );
    assert_eq!(
        numbered_path("documents/Mr. Smith - Ann.mobi", 2),
        "documents/Mr. Smith - Ann (2).mobi"
    );
    assert_eq!(numbered_path("Books/.hidden", 2), "Books/.hidden (2)");
    assert_eq!(numbered_path("Untitled", 2), "Untitled (2)");
}

#[test]
fn paths_that_fat_reads_as_one_file_have_one_fat_form() {
    assert_eq!(
        fat_form("Books/Jane Austen - Pride And Prejudice.kepub.epub"),
        fat_form("books/Jane Austen - Pride and Prejudice.kepub.epub")
    );
    // A name in decomposed form (NFD), as macOS can give it, and in another case.
    assert_eq!(
        fat_form("documents/E\u{301}mile.mobi"),
        fat_form("documents/émile.MOBI")
    );
    assert_ne!(fat_form("Books/Emma.epub"), fat_form("Books/Emma (2).epub"));
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("Homer - The Odyssey.KEPUB.epub"), b"").unwrap();
    assert!(fat_names(dir.path()).contains(&fat_form("homer - the odyssey.kepub.epub")));
    assert!(fat_names(&dir.path().join("missing")).is_empty());
}

#[test]
fn a_book_file_is_found_in_another_unicode_form_and_letter_case() {
    // The device stores the folder in lowercase and the name in decomposed form (NFD), as
    // macOS writes it; the library records the path in composed form (NFC).
    let dir = tempfile::tempdir().unwrap();
    let stored = dir
        .path()
        .join("books")
        .join("Piranesi (E\u{301}dition).kepub.epub");
    fs::create_dir_all(stored.parent().unwrap()).unwrap();
    fs::write(&stored, b"book").unwrap();
    let recorded = "Books/Piranesi (\u{c9}dition).kepub.epub";

    assert_eq!(stored_file(dir.path(), recorded), Some(stored.clone()));
    let found = find_file(dir.path(), recorded).expect("the file is found");
    assert_eq!(fs::read(&found).unwrap(), b"book");
    assert_eq!(stored_file(dir.path(), "Books/Piranesi.kepub.epub"), None);
    assert_eq!(stored_file(dir.path(), "../Piranesi.kepub.epub"), None);

    // A write at the recorded path replaces the stored file and adds no second file.
    let target = found_device_file(dir.path(), recorded).unwrap();
    fs::write(&target, b"new book").unwrap();
    assert_eq!(fs::read(&stored).unwrap(), b"new book");
    let names: Vec<_> = fs::read_dir(dir.path()).unwrap().collect();
    assert_eq!(names.len(), 1, "one folder: {names:?}");
    let names: Vec<_> = fs::read_dir(stored.parent().unwrap()).unwrap().collect();
    assert_eq!(names.len(), 1, "one file: {names:?}");

    // A path where no file is goes into the folder that the volume finds: no second
    // folder `Books` beside `books`.
    assert_eq!(
        found_device_file(dir.path(), "Books/New.kepub.epub").unwrap(),
        dir.path().join("books/New.kepub.epub")
    );
    assert_eq!(
        found_device_file(dir.path(), "Books/Sub/New.kepub.epub").unwrap(),
        dir.path().join("books/Sub/New.kepub.epub")
    );
    assert_eq!(
        found_device_file(dir.path(), "Comics/New.cbz").unwrap(),
        dir.path().join("Comics/New.cbz")
    );
}

#[test]
fn a_stored_name_in_the_same_unicode_form_goes_before_another_letter_case() {
    let dir = tempfile::tempdir().unwrap();
    let exact = dir.path().join("Emma.epub");
    let other = dir.path().join("EMMA.epub");
    fs::write(&exact, b"a").unwrap();
    fs::write(&other, b"b").unwrap();
    let names = fs::read_dir(dir.path()).unwrap().count();
    if names == 2 {
        // A file system that keeps both names (not FAT): the exact name wins.
        assert_eq!(stored_file(dir.path(), "Emma.epub"), Some(exact));
        assert_eq!(stored_file(dir.path(), "EMMA.epub"), Some(other));
    }
}

#[test]
fn a_stored_path_names_the_folders_that_the_volume_finds() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("books/Homer")).unwrap();
    fs::write(dir.path().join("books/Homer/Odyssey.epub"), b"book").unwrap();

    assert_eq!(
        stored_path(dir.path(), "Books/HOMER/odyssey.EPUB"),
        Some(dir.path().join("books/Homer/Odyssey.epub"))
    );
    assert_eq!(
        stored_path(dir.path(), "BOOKS/Homer/Iliad.epub"),
        Some(dir.path().join("books/Homer/Iliad.epub"))
    );
    assert_eq!(stored_path(dir.path(), "../books"), None);
    assert_eq!(
        stored_file(dir.path(), "BOOKS/Homer/Iliad.epub"),
        None,
        "a path whose file is not there is no stored file"
    );
    assert_eq!(
        stored_file(dir.path(), "Books/Homer"),
        None,
        "a folder is no stored file"
    );
}

#[cfg(unix)]
#[test]
fn a_stored_path_through_a_symbolic_link_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("books")).unwrap();

    assert_eq!(stored_path(dir.path(), "Books/New.kepub.epub"), None);
    assert!(found_device_file(dir.path(), "Books/New.kepub.epub").is_err());
    assert!(found_device_file(dir.path(), "books/New.kepub.epub").is_err());
}

#[test]
fn the_folders_of_a_device_find_a_name_in_another_letter_case() {
    let dir = tempfile::tempdir().unwrap();
    let pdf = dir.path().join("Dune.PDF");
    fs::write(&pdf, b"pdf").unwrap();
    fs::create_dir(dir.path().join("Dune.sdr")).unwrap();
    let folders = FatFolders::default();

    let found = folders
        .entry(&dir.path().join("dune.pdf"))
        .expect("the PDF");
    assert_eq!(fs::read(&found).unwrap(), b"pdf");
    assert!(
        folders
            .entry(&dir.path().join("Dune.SDR"))
            .is_some_and(|f| f.is_dir())
    );
    assert_eq!(folders.entry(&dir.path().join("Dune.mobi")), None);
    assert_eq!(folders.entry(&dir.path().join("missing/Dune.mobi")), None);
    assert_eq!(stored_entry(dir.path(), "DUNE.pdf"), Some(pdf));
}

#[test]
fn a_name_beside_a_book_in_another_form_is_not_taken_from_another_book_of_that_form() {
    let dir = tempfile::tempdir().unwrap();
    let composed = dir.path().join("Caf\u{e9}.mobi");
    let decomposed = dir.path().join("Cafe\u{301}.mobi");
    fs::write(&composed, b"sent").unwrap();
    fs::write(&decomposed, b"copied").unwrap();
    if fs::read_dir(dir.path()).unwrap().count() != 2 {
        // APFS on a Mac keeps one file for both Unicode forms.
        ryn_test_rules::skip("the file system of the test keeps one file for both Unicode forms");
        return;
    }
    let decomposed_sdr = dir.path().join("Cafe\u{301}.sdr");
    fs::create_dir(&decomposed_sdr).unwrap();
    let folders = FatFolders::default();

    // The `.sdr` folder in NFD belongs to the book in NFD, not to the book in NFC.
    assert_eq!(beside(&folders, &composed), None);
    assert_eq!(beside(&folders, &decomposed), Some(decomposed_sdr.clone()));
    // The book in NFC has its own folder: each book finds its own.
    let composed_sdr = dir.path().join("Caf\u{e9}.sdr");
    fs::create_dir(&composed_sdr).unwrap();
    let folders = FatFolders::default();
    assert_eq!(beside(&folders, &composed), Some(composed_sdr.clone()));
    assert_eq!(beside(&folders, &decomposed), Some(decomposed_sdr));
    // A name that only the book in NFC gives more closely (another letter case in its own
    // form) is its own.
    fs::remove_dir(&composed_sdr).unwrap();
    let upper = dir.path().join("CAF\u{c9}.sdr");
    fs::create_dir(&upper).unwrap();
    assert_eq!(beside(&FatFolders::default(), &composed), Some(upper));
    // Once the book in NFC is gone (a removal), the folder of the other book stays its own.
    fs::remove_file(&composed).unwrap();
    assert_eq!(
        beside(&FatFolders::default(), &composed)
            .and_then(|found| found.file_name().map(|n| n.to_owned())),
        Some(std::ffi::OsString::from("CAF\u{c9}.sdr"))
    );
}

#[test]
fn a_name_beside_a_lone_book_is_found_in_another_form_and_letter_case() {
    let dir = tempfile::tempdir().unwrap();
    let book = dir.path().join("Caf\u{e9}.mobi");
    fs::write(&book, b"book").unwrap();
    let stored = dir.path().join("CAFE\u{301}.SDR");
    fs::create_dir(&stored).unwrap();
    let found = beside(&FatFolders::default(), &book).expect("the folder of the book");
    assert!(found.is_dir());
}

#[test]
fn a_stored_name_byte_for_byte_goes_before_another_unicode_form() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("Caf\u{e9}.mobi"), b"composed").unwrap();
    fs::write(dir.path().join("Cafe\u{301}.mobi"), b"decomposed").unwrap();
    if fs::read_dir(dir.path()).unwrap().count() != 2 {
        ryn_test_rules::skip("the file system of the test keeps one file for both Unicode forms");
        return;
    }
    for (name, bytes) in [
        ("Caf\u{e9}.mobi", &b"composed"[..]),
        ("Cafe\u{301}.mobi", &b"decomposed"[..]),
    ] {
        let found = stored_entry(dir.path(), name).unwrap();
        assert_eq!(fs::read(found).unwrap(), bytes, "{name:?}");
    }
}

/// True if `name` is a book file in these tests: a Kindle book extension.
fn is_book(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["mobi", "azw", "pdf"].contains(&e.to_ascii_lowercase().as_str()))
}

/// The `.sdr` folder beside `book` that a read of the book takes ([`FatFolders::beside`]).
fn beside(folders: &FatFolders, book: &Path) -> Option<PathBuf> {
    folders
        .beside(book, &is_book, &|book: &Path| book.with_extension("sdr"))
        .map(|found| found.path)
}
