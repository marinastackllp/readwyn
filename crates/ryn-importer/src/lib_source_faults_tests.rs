use super::*;

use ryn_api::fault::Fault;
use ryn_fixtures::calibre;

fn library() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    (dir, source)
}

fn index_of(library: &CalibreLibrary, id: u64) -> usize {
    library
        .books()
        .iter()
        .position(|b| b.id == BookId(id))
        .unwrap()
}

const EMMA_FOLDER: &str = "Jane Austen/Emma (3)";
const EMMA_FILE: &str = "Jane Austen/Emma (3)/Emma - Jane Austen.epub";

#[test]
fn fault_a_calibre_folder_that_goes_away_during_the_import_stops_it() {
    let (dir, source) = library();
    let library = CalibreLibrary::open(&source).unwrap();
    std::fs::rename(&source, dir.path().join("moved")).unwrap();
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let mut warnings = Vec::new();
    let result = library.book_events(index_of(&library, 3), &blobs, Timestamp(0), &mut warnings);
    let error = result.expect_err("a book arrived without the file that the scan found");
    assert_eq!(error.fault(), Some(Fault::FolderGone), "{error}");
    let api = ryn_api::ApiError::from(error);
    assert_eq!(api.message, Fault::FolderGone.message());
    assert_eq!(api.kind, ryn_api::ErrorKind::Io);
}

#[test]
fn fault_a_book_file_that_goes_away_during_the_import_stops_it() {
    let (dir, source) = library();
    let library = CalibreLibrary::open(&source).unwrap();
    std::fs::remove_file(source.join(EMMA_FILE)).unwrap();
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let mut warnings = Vec::new();
    let result = library.book_events(index_of(&library, 3), &blobs, Timestamp(0), &mut warnings);
    let error = result.expect_err("a book arrived without the file that the scan found");
    assert_eq!(error.fault(), Some(Fault::FileGone), "{error}");
}

#[test]
fn fault_a_book_folder_that_goes_away_during_the_import_is_a_folder_that_is_gone() {
    let (dir, source) = library();
    let library = CalibreLibrary::open(&source).unwrap();
    std::fs::rename(source.join(EMMA_FOLDER), dir.path().join("Emma")).unwrap();
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let mut warnings = Vec::new();
    let result = library.book_events(index_of(&library, 3), &blobs, Timestamp(0), &mut warnings);
    assert_eq!(
        result.map(|_| ()).map_err(|e| e.fault()),
        Err(Some(Fault::FolderGone))
    );
}

#[test]
fn fault_a_cover_that_goes_away_during_the_import_stops_it() {
    let (dir, source) = library();
    let library = CalibreLibrary::open(&source).unwrap();
    std::fs::remove_file(source.join(EMMA_FOLDER).join("cover.jpg")).unwrap();
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let mut warnings = Vec::new();
    let result = library.book_events(index_of(&library, 3), &blobs, Timestamp(0), &mut warnings);
    assert_eq!(
        result.map(|_| ()).map_err(|e| e.fault()),
        Err(Some(Fault::FileGone)),
        "a book arrived without the cover that the scan found"
    );
}

#[test]
fn fault_a_file_that_was_missing_at_the_scan_stays_a_warning() {
    let (dir, source) = library();
    std::fs::remove_file(source.join(EMMA_FILE)).unwrap();
    let library = CalibreLibrary::open(&source).unwrap();
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let mut warnings = Vec::new();
    let events = library
        .book_events(index_of(&library, 3), &blobs, Timestamp(0), &mut warnings)
        .unwrap();
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::FormatAdded { .. })),
        "the import copied a file that is missing"
    );
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("Emma"), "{warnings:?}");
}

#[test]
fn fault_a_blob_folder_that_is_gone_gives_the_message_of_the_fault() {
    let (dir, source) = library();
    let library = CalibreLibrary::open(&source).unwrap();
    let blobs = BlobStore::new(dir.path().join("library gone").join("blobs"));
    let mut warnings = Vec::new();
    let error = library
        .book_events(index_of(&library, 3), &blobs, Timestamp(0), &mut warnings)
        .expect_err("the blob store made a folder above its own");
    assert_eq!(error.fault(), Some(Fault::FolderGone), "{error}");
    let api = ryn_api::ApiError::from(error);
    assert_eq!(api.message, Fault::FolderGone.message());
    assert!(
        !api.message.contains("os error"),
        "the user reads the words of the system: {}",
        api.message
    );
}

#[cfg(unix)]
#[test]
fn fault_a_book_file_without_permission_gives_the_message_of_the_fault() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, source) = library();
    let file = source.join(EMMA_FILE);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::File::open(&file).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    let library = CalibreLibrary::open(&source).unwrap();
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let mut warnings = Vec::new();
    let error = library
        .book_events(index_of(&library, 3), &blobs, Timestamp(0), &mut warnings)
        .expect_err("a book arrived without a file that does not read");
    assert_eq!(error.fault(), Some(Fault::NoAccess), "{error}");
    assert_eq!(
        ryn_api::ApiError::from(error).message,
        Fault::NoAccess.message()
    );
}

#[cfg(unix)]
#[test]
fn fault_a_book_folder_without_permission_gives_the_message_of_the_fault() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, source) = library();
    let folder = source.join(EMMA_FOLDER);
    let set_mode = |mode| {
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    set_mode(0o000);
    if std::fs::read_dir(&folder).is_ok() {
        set_mode(0o700);
        ryn_test_rules::skip("the test runs as the superuser, who opens each folder");
        return;
    }
    let import = || {
        let library = CalibreLibrary::open(&source)?;
        let blobs = BlobStore::new(dir.path().join("blobs"));
        let mut warnings = Vec::new();
        library.book_events(index_of(&library, 3), &blobs, Timestamp(0), &mut warnings)?;
        Ok(warnings)
    };
    let closed = import();
    set_mode(0o700);
    std::fs::rename(source.join(EMMA_FILE), folder.join("Other name.epub")).unwrap();
    set_mode(0o300);
    let not_listed = import();
    set_mode(0o700);
    let fault = |result: Result<Vec<String>, ImportError>| result.map_err(|error| error.fault());
    assert_eq!(
        (fault(closed), fault(not_listed)),
        (Err(Some(Fault::NoAccess)), Err(Some(Fault::NoAccess)))
    );
}

#[cfg(unix)]
#[test]
fn fault_a_calibre_library_without_permission_gives_the_message_of_the_fault() {
    use std::os::unix::fs::PermissionsExt;
    let (_dir, source) = library();
    let set_mode = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    let fault = || {
        CalibreLibrary::open(&source)
            .err()
            .expect("a library without permission opened")
            .fault()
    };
    let database = source.join("metadata.db");
    set_mode(&database, 0o000);
    if std::fs::File::open(&database).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    let of_database = fault();
    set_mode(&database, 0o600);
    set_mode(&source, 0o000);
    let of_folder = fault();
    set_mode(&source, 0o700);
    assert_eq!(
        (of_database, of_folder),
        (Some(Fault::NoAccess), Some(Fault::NoAccess))
    );
}

#[test]
fn fault_an_error_of_sqlite_gives_the_fault_of_the_store() {
    let error = |code| {
        ImportError::Database(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(code),
            Some("disk I/O error".into()),
        ))
    };
    assert_eq!(
        error(rusqlite::ffi::SQLITE_IOERR).fault(),
        Some(Fault::DiskError)
    );
    assert_eq!(
        error(rusqlite::ffi::SQLITE_NOMEM).fault(),
        Some(Fault::LowMemory)
    );
    assert_eq!(error(rusqlite::ffi::SQLITE_CORRUPT).fault(), None);
    let api = ryn_api::ApiError::from(error(rusqlite::ffi::SQLITE_CORRUPT));
    assert!(api.message.contains("calibre database"), "{}", api.message);
}

#[test]
fn fault_a_library_that_is_not_a_calibre_library_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let error = CalibreLibrary::open(dir.path())
        .err()
        .expect("an empty folder opened as a calibre library");
    assert_eq!(error.fault(), None);
    assert_eq!(
        ryn_api::ApiError::from(error).kind,
        ryn_api::ErrorKind::NotFound
    );
}

#[test]
fn fault_a_calibre_library_on_a_disk_that_left_asks_for_its_disk() {
    // ERROR_NOT_READY, ENXIO.
    let code = if cfg!(windows) { 21 } else { 6 };
    let source = Path::new("Calibre Library");
    let error = not_opened(source, &io::Error::from_raw_os_error(code));
    assert_eq!(error.fault(), Some(Fault::FolderGone), "{error}");
}

#[test]
fn fault_a_read_that_the_network_ends_stops_the_import() {
    let error = |kind| std::io::Error::from(kind);
    let path = Path::new("Emma - Jane Austen.epub");
    for kind in [
        std::io::ErrorKind::TimedOut,
        std::io::ErrorKind::StaleNetworkFileHandle,
        std::io::ErrorKind::Deadlock,
    ] {
        let signature = read_by_import::<bool>(path, Err(error(kind)));
        let cover = read_by_import::<Option<Vec<u8>>>(path, Err(error(kind)));
        let copy = ImportError::from(StoreError::io(path, error(kind)));
        assert_eq!(
            [
                signature.map(|_| ()).map_err(|error| error.fault()),
                cover.map(|_| ()).map_err(|error| error.fault()),
                Err(copy.fault()),
            ],
            [Err(Some(Fault::DiskError)); 3],
            "{kind:?}"
        );
    }
}

#[test]
fn a_name_in_its_other_unicode_form_is_found() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let composed = "Caf\u{e9}";
    let decomposed = "Cafe\u{301}";
    std::fs::create_dir(root.join(decomposed)).unwrap();
    std::fs::write(root.join(decomposed).join("Book.epub"), b"book").unwrap();
    let wanted = root.join(composed).join("Book.epub");
    match library_file(&root, &wanted) {
        LibraryFile::File { size, .. } => assert_eq!(size, 4),
        _ => panic!("the file in its other form is not found"),
    }
    assert!(matches!(
        library_file(&root, &root.join("Other").join("Book.epub")),
        LibraryFile::Missing
    ));
}
