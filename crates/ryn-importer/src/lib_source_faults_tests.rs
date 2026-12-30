use super::*;

use super::support::{events_of, formats, library, try_events_of};
use ryn_api::fault::Fault;

const EMMA_FOLDER: &str = "Jane Austen/Emma (3)";
const EMMA_FILE: &str = "Jane Austen/Emma (3)/Emma - Jane Austen.epub";
const EMMA_COVER: &str = "Jane Austen/Emma (3)/cover.jpg";

/// A book without the file that the scan found would be a loss without a word.
#[test]
fn fault_a_part_of_the_library_that_goes_away_during_the_import_stops_it() {
    let (dir, source) = library();
    let library = CalibreLibrary::open(&source).unwrap();
    let away = dir.path().join("away");
    for (part, fault) in [
        ("", Fault::FolderGone),
        (EMMA_FOLDER, Fault::FolderGone),
        (EMMA_FILE, Fault::FileGone),
        (EMMA_COVER, Fault::FileGone),
    ] {
        let part = source.join(part);
        std::fs::rename(&part, &away).unwrap();
        let result = try_events_of(dir.path(), &library, 3);
        std::fs::rename(&away, &part).unwrap();
        let error = result.expect_err(&format!("{} is away", part.display()));
        assert_eq!(error.fault(), Some(fault), "{}: {error}", part.display());
        let api = ryn_api::ApiError::from(error);
        assert_eq!(api.message, fault.message());
        assert_eq!(api.kind, ryn_api::ErrorKind::Io);
    }
}

#[cfg(unix)]
#[test]
fn fault_a_part_of_the_library_without_permission_gives_the_message_of_the_fault() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, source) = library();
    let file = source.join(EMMA_FILE);
    let set_mode = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    set_mode(&file, 0o000);
    if std::fs::File::open(&file).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    set_mode(&file, 0o600);
    let import = || {
        let library = CalibreLibrary::open(&source)?;
        try_events_of(dir.path(), &library, 3)
    };
    let check = |what: &str, part: &Path, closed: u32, open: u32| {
        set_mode(part, closed);
        let result = import();
        set_mode(part, open);
        let error = result.expect_err(what);
        assert_eq!(error.fault(), Some(Fault::NoAccess), "{what}: {error}");
        assert_eq!(
            ryn_api::ApiError::from(error).message,
            Fault::NoAccess.message()
        );
    };
    let folder = source.join(EMMA_FOLDER);
    check("the file of a book", &file, 0o000, 0o600);
    check("the folder of a book", &folder, 0o000, 0o700);
    check("the database", &source.join("metadata.db"), 0o000, 0o600);
    check("the library", &source, 0o000, 0o700);
    // The search for the other Unicode form of the name needs the list of the folder.
    std::fs::rename(&file, folder.join("Other name.epub")).unwrap();
    check("the list of the folder of a book", &folder, 0o300, 0o700);
}

#[test]
fn fault_a_file_that_was_missing_at_the_scan_stays_a_warning() {
    let (dir, source) = library();
    std::fs::remove_file(source.join(EMMA_FILE)).unwrap();
    let library = CalibreLibrary::open(&source).unwrap();
    let (events, warnings) = events_of(dir.path(), &library, 3);
    assert!(matches!(
        &events[0],
        Event::BookAdded { title, .. } if title == "Emma"
    ));
    assert_eq!(formats(&events), []);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("Emma"), "{warnings:?}");
}

#[test]
fn fault_a_blob_folder_that_is_gone_gives_the_message_of_the_fault() {
    let (dir, source) = library();
    let library = CalibreLibrary::open(&source).unwrap();
    let error = try_events_of(&dir.path().join("library gone"), &library, 3)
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
        other => panic!("the file in its other form is not found: {other:?}"),
    }
    assert!(matches!(
        library_file(&root, &root.join("Other").join("Book.epub")),
        LibraryFile::Missing
    ));
}

#[test]
fn a_damaged_library_shows_no_path_at_an_import() {
    let damaged = ImportError::Store(StoreError::Corrupt {
        path: "/x/000007.jsonl".into(),
        line: 3,
        message: "expected value".to_owned(),
    });
    let error = ryn_api::ApiError::from(damaged);
    assert_eq!(error.message, Fault::FileFailed.message());
}
