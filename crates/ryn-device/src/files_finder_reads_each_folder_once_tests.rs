// Tests of `FileFinder` in `crates/ryn-device/src/files.rs` (`docs/security.md`, "A
// connected Kobo or Kindle"): a lookup of many files that are not at their joined path
// (`FileFinder::find`) or under their stored names (`FileFinder::stored`) reads each
// folder of the device once.

use super::*;

use unicode_normalization::UnicodeNormalization;

#[test]
fn fix_a_finder_finds_the_files_that_find_file_finds() {
    let root = tempfile::tempdir().unwrap();
    let books = root.path().join("Books");
    fs::create_dir_all(&books).unwrap();
    let decomposed: String = "Café 1.epub".nfd().collect();
    fs::write(books.join(&decomposed), b"x").unwrap();
    fs::write(books.join("Plain.epub"), b"x").unwrap();
    let mut finder = FileFinder::new();
    for relative in [
        "Books/Café 1.epub",
        "Books/Plain.epub",
        "Books/Missing.epub",
        "../Books/Plain.epub",
        "Books",
    ] {
        assert_eq!(
            finder.find(root.path(), relative),
            find_file(root.path(), relative),
            "{relative}"
        );
    }
    assert!(finder.find(root.path(), "Books/Café 1.epub").is_some());
    assert_eq!(finder.find(root.path(), "Books/Missing.epub"), None);
}

/// The file system of Linux keeps the bytes of a name, so a name in NFD is not at the
/// joined path of its NFC form: the lookup reads the folder. APFS finds such a name at
/// its joined path, so the check runs on Linux. A file system of Linux that finds a name
/// in another normal form too (ZFS with `normalization`, as the root of a container can
/// be) needs no lookup in the folder: the check does not apply there.
#[cfg(target_os = "linux")]
#[test]
fn fix_a_finder_reads_each_folder_once() {
    let root = tempfile::tempdir().unwrap();
    let books = root.path().join("Books");
    fs::create_dir_all(&books).unwrap();
    let first: String = "Café 1.epub".nfd().collect();
    fs::write(books.join(&first), b"x").unwrap();
    if books.join("Café 1.epub").is_file() {
        ryn_test_rules::skip("the file system of the test finds a name in another Unicode form");
        return;
    }
    let mut finder = FileFinder::new();
    assert_eq!(
        finder.find(root.path(), "Books/Café 1.epub"),
        Some(books.join(&first))
    );
    // A file that comes after the first lookup in the folder is not in the names that the
    // finder read: the finder did not read the folder again.
    let second: String = "Café 2.epub".nfd().collect();
    fs::write(books.join(&second), b"x").unwrap();
    assert_eq!(finder.find(root.path(), "Books/Café 2.epub"), None);
    assert_eq!(
        find_file(root.path(), "Books/Café 2.epub"),
        Some(books.join(&second))
    );
}

#[cfg(unix)]
#[test]
fn fix_a_finder_takes_no_symbolic_link() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("x.epub"), b"x").unwrap();
    let link: String = "Lïnk".nfd().collect();
    std::os::unix::fs::symlink(outside.path(), root.path().join(&link)).unwrap();
    let mut finder = FileFinder::new();
    assert_eq!(finder.find(root.path(), "Lïnk/x.epub"), None);
}

#[test]
fn fix_a_finder_gives_the_stored_files_that_stored_file_gives() {
    let root = tempfile::tempdir().unwrap();
    let books = root.path().join("books");
    fs::create_dir_all(&books).unwrap();
    let decomposed: String = "Café 1.epub".nfd().collect();
    fs::write(books.join(&decomposed), b"x").unwrap();
    fs::write(books.join("Plain.epub"), b"x").unwrap();
    fs::create_dir_all(books.join("Folder.epub")).unwrap();
    let mut finder = FileFinder::new();
    for relative in [
        "Books/Café 1.epub",
        "books/Café 1.epub",
        "BOOKS/PLAIN.EPUB",
        "Books/Plain.epub",
        "Books/Missing.epub",
        "Books/Folder.epub",
        "Books",
        "../books/Plain.epub",
        "",
    ] {
        assert_eq!(
            finder.stored(root.path(), relative),
            stored_file(root.path(), relative),
            "{relative}"
        );
    }
    assert_eq!(
        finder.stored(root.path(), "BOOKS/PLAIN.EPUB"),
        Some(books.join("Plain.epub"))
    );
}

/// A file system that keeps the bytes of a name (Linux) holds a name and the same name in
/// another letter case as two entries. The finder takes the closest one, as
/// [`stored_file`] does, and reads the folder once for all its lookups.
#[cfg(target_os = "linux")]
#[test]
fn fix_a_finder_reads_each_folder_once_for_the_stored_names() {
    let root = tempfile::tempdir().unwrap();
    let books = root.path().join("Books");
    fs::create_dir_all(&books).unwrap();
    fs::write(books.join("Emma.epub"), b"x").unwrap();
    fs::write(books.join("EMMA.epub"), b"x").unwrap();
    if books.join("emma.EPUB").is_file() {
        ryn_test_rules::skip("the file system of the test finds a name in any letter case");
        return;
    }
    let mut finder = FileFinder::new();
    assert_eq!(
        finder.stored(root.path(), "Books/EMMA.epub"),
        Some(books.join("EMMA.epub"))
    );
    assert_eq!(
        finder.stored(root.path(), "Books/emma.EPUB"),
        stored_file(root.path(), "Books/emma.EPUB")
    );
    // A file that comes after the first lookup in the folder is not in the names that the
    // finder read: the finder did not read the folder again.
    fs::write(books.join("Later.epub"), b"x").unwrap();
    assert_eq!(finder.stored(root.path(), "Books/Later.epub"), None);
    assert_eq!(
        stored_file(root.path(), "Books/Later.epub"),
        Some(books.join("Later.epub"))
    );
}

#[cfg(unix)]
#[test]
fn fix_a_finder_gives_no_stored_file_through_a_symbolic_link() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("x.epub"), b"x").unwrap();
    std::os::unix::fs::symlink(outside.path(), root.path().join("Link")).unwrap();
    let mut finder = FileFinder::new();
    assert_eq!(finder.stored(root.path(), "link/x.epub"), None);
    assert_eq!(finder.stored(root.path(), "Link/x.epub"), None);
}

#[test]
fn fix_a_finder_gives_the_files_for_a_write_that_found_device_file_gives() {
    let root = tempfile::tempdir().unwrap();
    let books = root.path().join("books");
    fs::create_dir_all(&books).unwrap();
    let decomposed: String = "Café 1.epub".nfd().collect();
    fs::write(books.join(&decomposed), b"x").unwrap();
    let mut finder = FileFinder::new();
    for relative in [
        "Books/Café 1.epub",
        "Books/New.epub",
        "New/Folder/New.epub",
        "books/Café 1.epub",
        "../books/New.epub",
    ] {
        assert_eq!(
            finder.found(root.path(), relative).ok(),
            found_device_file(root.path(), relative).ok(),
            "{relative}"
        );
    }
}

/// A send writes files between its lookups: the finder learns each file and folder that the
/// send wrote, so a later lookup finds them as the FAT volume does, without a new read of
/// their folders.
#[test]
#[cfg_attr(windows, ignore = "NTFS finds a name in any letter case by design")]
fn fix_a_finder_finds_the_files_that_the_step_wrote() {
    let root = tempfile::tempdir().unwrap();
    let books = root.path().join("books");
    fs::create_dir_all(&books).unwrap();
    // A file system that finds a name in any letter case (APFS, NTFS) finds each path at
    // its joined path: the check is for one that compares names byte for byte.
    if root.path().join("BOOKS").is_dir() {
        ryn_test_rules::skip("the file system of the test finds a name in any letter case");
        return;
    }
    fs::write(books.join("Old.epub"), b"x").unwrap();
    let mut finder = FileFinder::new();
    // The first lookups read the root and `books/`, and `New/` is not there.
    let first = finder.found(root.path(), "Books/First.epub").unwrap();
    assert_eq!(first, books.join("First.epub"));
    let deep = finder.found(root.path(), "New/Deep.epub").unwrap();
    assert_eq!(deep, root.path().join("New/Deep.epub"));
    // The step writes both files, and a folder `New/`.
    fs::write(&first, b"x").unwrap();
    finder.learn(root.path(), &first);
    fs::create_dir_all(deep.parent().unwrap()).unwrap();
    fs::write(&deep, b"x").unwrap();
    finder.learn(root.path(), &deep);
    for (relative, file) in [
        ("BOOKS/FIRST.EPUB", &first),
        ("new/deep.EPUB", &deep),
        ("Books/old.epub", &books.join("Old.epub")),
    ] {
        assert_eq!(
            finder.found(root.path(), relative).ok().as_ref(),
            Some(file)
        );
        assert_eq!(finder.stored(root.path(), relative).as_ref(), Some(file));
    }
    // A path outside the root changes nothing.
    finder.learn(root.path(), Path::new("/elsewhere/x.epub"));
}
