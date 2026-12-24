use super::device_write_back_bounds_its_downloads_tests::{kobo_copy, wired_naming};
use super::*;

#[test]
fn a_write_back_without_its_app_folder_fails_before_it_writes_to_the_device() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let app = base.path().join("app");
    copy.backups = app.join("kobo-backups");
    let database = copy.mount.join(DATABASE);
    fs::create_dir_all(database.parent().unwrap()).unwrap();
    fs::write(&database, b"the database").unwrap();
    copy.hashes
        .insert(DATABASE.to_owned(), sha256_hex(b"the database"));
    let (wired, _asked) = wired_naming(vec![DATABASE.to_owned(), "Books/New.epub".to_owned()]);

    let error = copy.write_back(&wired).unwrap_err();

    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(!app.exists(), "the app folder was made again");
    assert_eq!(fs::read(&database).unwrap(), b"the database");
    assert!(!copy.mount.join("Books/New.epub").exists());
}

#[test]
fn a_kindle_backup_without_its_app_folder_fails() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    copy.kindle = true;
    let app = base.path().join("app");
    copy.backups = app.join("kobo-backups");
    fs::create_dir_all(copy.mount.join("documents")).unwrap();
    fs::write(copy.mount.join("documents/Book.mbp"), b"sidecar").unwrap();
    let changes: Vec<(String, Option<Vec<u8>>)> =
        vec![("documents/Book.mbp".to_owned(), Some(b"new".to_vec()))];

    let error = copy.check_and_back_up_kindle(&changes).unwrap_err();

    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(!app.exists(), "the app folder was made again");
}

#[test]
fn a_write_back_removes_what_a_stopped_write_back_left_beside_its_file() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let books = copy.mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    let left = books.join(".New.epub.99999999-1a.tmp");
    fs::write(&left, b"part").unwrap();
    let (wired, _asked) = wired_naming(vec!["Books/New.epub".to_owned()]);

    copy.write_back(&wired).unwrap();

    assert_eq!(fs::read(books.join("New.epub")).unwrap(), b"a book");
    let names: Vec<String> = fs::read_dir(&books)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["New.epub".to_owned()]);
}

#[cfg(unix)]
#[test]
fn a_read_error_of_an_e_reader_that_is_still_there_is_a_disk_error() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir_all(&mount).unwrap();
    let eio = || std::io::Error::from_raw_os_error(libc::EIO);

    let there = device_io(&mount, &mount.join(DATABASE), eio(), Access::Read);
    let gone = base.path().join("gone");
    let left = device_io(&gone, &gone.join(DATABASE), eio(), Access::Read);

    assert_eq!(there.message, Fault::DiskError.message());
    assert_eq!(left.message, Fault::DeviceGone.message());
    assert_eq!(fs::read_dir(&mount).unwrap().count(), 0);
}

#[test]
fn a_copy_without_its_app_folder_lets_no_server_change_begin() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let app = base.path().join("app");
    copy.backups = app.join("kobo-backups");

    let error = copy.check_app_folder().unwrap_err();

    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(!app.exists(), "the app folder was made again");
    fs::create_dir(&app).unwrap();
    assert!(copy.check_app_folder().is_ok());
}

#[test]
fn a_book_with_a_long_name_goes_to_the_device() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir_all(&mount).unwrap();
    let staged = base.path().join("staged");
    fs::write(&staged, b"a book").unwrap();
    // The longest name that a send gives a book.
    let name = ryn_device::files::sanitize_component(&"漢".repeat(100));
    let book = format!("Books/{name}.kepub.epub");
    place_files(&mount, vec![(book.clone(), Some(staged))]).unwrap();
    assert_eq!(fs::read(mount.join(&book)).unwrap(), b"a book");
    assert_eq!(fs::read_dir(mount.join("Books")).unwrap().count(), 1);
}

#[test]
fn a_removal_from_a_device_that_left_is_an_error() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    let removals = || vec![("Books/Dune.kepub.epub".to_owned(), None)];

    let error = place_files(&mount, removals()).unwrap_err();

    assert_eq!(error.message, Fault::DeviceGone.message());
    fs::create_dir(&mount).unwrap();
    place_files(&mount, removals()).unwrap();
}
