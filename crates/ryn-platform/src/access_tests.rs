use std::collections::HashMap;

use super::*;

/// Bookmarks whose content is the folder path, and after a `|` the count of the bookmarks
/// that this value made before it. A folder in `gone` does not resolve. A bookmark in
/// `stale` opens and is stale. `asked` holds the folder and the access of each bookmark that
/// this value made. `opened_with` holds the folder and the access of each bookmark of this
/// value that opened: the access that the process got.
#[derive(Default)]
struct FakeBookmarks {
    gone: Mutex<HashSet<PathBuf>>,
    stale: Mutex<HashSet<Vec<u8>>>,
    opened: Mutex<Vec<PathBuf>>,
    made: Mutex<u32>,
    asked: Mutex<Vec<(PathBuf, FolderUse)>>,
    access: Mutex<HashMap<Vec<u8>, FolderUse>>,
    opened_with: Mutex<Vec<(PathBuf, FolderUse)>>,
}

impl Bookmarks for FakeBookmarks {
    fn create(&self, folder: &Path, with: FolderUse) -> ApiResult<Vec<u8>> {
        self.asked.lock().push((folder.to_owned(), with));
        let mut made = self.made.lock();
        let bookmark = format!("{}|{made}", folder.display()).into_bytes();
        *made += 1;
        self.access.lock().insert(bookmark.clone(), with);
        Ok(bookmark)
    }

    fn open(&self, bookmark: &[u8]) -> Option<Opened> {
        let text = String::from_utf8(bookmark.to_vec()).unwrap();
        let folder = PathBuf::from(text.rsplit_once('|').unwrap().0);
        if self.gone.lock().contains(&folder) {
            return None;
        }
        self.opened.lock().push(folder.clone());
        if let Some(with) = self.access.lock().get(bookmark) {
            self.opened_with.lock().push((folder.clone(), *with));
        }
        Some(Opened {
            folder,
            stale: self.stale.lock().contains(bookmark),
        })
    }
}

/// The bookmark of `folder` in the file `access.json`, as text.
fn saved_bookmark(file: &Path, folder: &Path) -> String {
    let saved: AccessFile = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    let entry = saved
        .folders
        .iter()
        .chain(&saved.command_line)
        .find(|e| e.path == folder)
        .unwrap();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&entry.bookmark)
        .unwrap();
    String::from_utf8(bytes).unwrap()
}

/// A bookmark that the system calls stale opens, and the open makes it again while it has
/// access to the folder: the new bookmark replaces the stale one in `access.json`, in the
/// folders of the tasks and in the folders of the command line.
#[test]
fn a_stale_bookmark_is_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let app = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let books = Path::new("/Users/me/Books");
    app.remember(books, FolderUse::Read).unwrap();
    app.allow(books).unwrap();
    let old = saved_bookmark(&file, books);

    // The background server opens the folder, and the system says that the bookmark is
    // stale.
    let fake = Arc::new(FakeBookmarks {
        made: Mutex::new(10),
        ..FakeBookmarks::default()
    });
    fake.stale.lock().insert(old.clone().into_bytes());
    let server = FolderAccess::new(file.clone(), fake.clone());
    assert!(server.open(&books.join("a.epub")));
    let new = saved_bookmark(&file, books);
    assert_ne!(new, old, "the stale bookmark was not made again");
    assert_eq!(new, "/Users/me/Books|10");

    // The new bookmark opens and is not stale: no other bookmark is made.
    let later = FolderAccess::new(file.clone(), fake.clone());
    assert!(later.open(books));
    assert_eq!(*fake.made.lock(), 11);
}

/// A bookmark that is not stale stays as it is.
#[test]
fn a_bookmark_that_is_not_stale_stays() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let app = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let books = Path::new("/Users/me/Books");
    app.remember(books, FolderUse::Read).unwrap();
    let before = fs::read(&file).unwrap();
    let server = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    assert!(server.open(books));
    assert_eq!(fs::read(&file).unwrap(), before);
}

#[test]
fn the_user_home_is_a_folder() {
    assert!(user_home().is_some_and(|home| home.is_dir()));
}

#[test]
fn a_remembered_folder_opens_in_another_process() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let app = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let kobo = Path::new("/Volumes/KOBOeReader");
    app.remember(kobo, FolderUse::ReadWrite).unwrap();
    assert!(app.open(&kobo.join(".kobo/KoboReader.sqlite")));

    // The background server reads the same file.
    let fake = Arc::new(FakeBookmarks::default());
    let server = FolderAccess::new(file, fake.clone());
    assert!(server.open(&kobo.join(".kobo/version")));
    assert!(server.open(kobo));
    assert_eq!(fake.opened.lock().len(), 1, "opened once");
}

#[test]
fn the_bookmark_of_a_file_goes_once_the_app_read_it() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let access = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let kobo = Path::new("/Volumes/KOBOeReader");
    let book = Path::new("/Users/me/Downloads/book.epub");
    access.remember(kobo, FolderUse::ReadWrite).unwrap();
    access.remember(book, FolderUse::Read).unwrap();
    // The app is another process than the background server that got the file.
    let app = FolderAccess::new(file, Arc::new(FakeBookmarks::default()));
    assert!(app.open(book));
    app.forget(book);
    let later = FolderAccess::new(
        dir.path().join("access.json"),
        Arc::new(FakeBookmarks::default()),
    );
    assert!(!later.open(book));
    assert!(later.open(&kobo.join(".kobo/version")), "the folder stays");
}
#[test]
fn a_folder_that_was_not_selected_stays_closed() {
    let dir = tempfile::tempdir().unwrap();
    let access = FolderAccess::new(
        dir.path().join("access.json"),
        Arc::new(FakeBookmarks::default()),
    );
    access
        .remember(Path::new("/Users/sid/Calibre Library"), FolderUse::Read)
        .unwrap();
    assert!(!access.open(Path::new("/Volumes/KOBOeReader")));
    assert!(!access.open(Path::new("/Users/sid/Calibre Library 2")));
}

#[test]
fn a_disconnected_kobo_does_not_open() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let kobo = Path::new("/Volumes/KOBOeReader");
    FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()))
        .remember(kobo, FolderUse::ReadWrite)
        .unwrap();
    let fake = Arc::new(FakeBookmarks::default());
    fake.gone.lock().insert(kobo.to_owned());
    assert!(!FolderAccess::new(file, fake).open(kobo));
}

#[test]
fn selecting_a_folder_again_keeps_one_bookmark() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let access = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let kobo = Path::new("/Volumes/KOBOeReader");
    access.remember(kobo, FolderUse::ReadWrite).unwrap();
    access.remember(kobo, FolderUse::ReadWrite).unwrap();
    let saved: AccessFile = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    assert_eq!(saved.folders.len(), 1);
}

#[test]
fn the_folders_of_the_command_line_are_listed_apart_from_the_selected_ones() {
    let dir = tempfile::tempdir().unwrap();
    let access = FolderAccess::new(
        dir.path().join("access.json"),
        Arc::new(FakeBookmarks::default()),
    );
    access
        .remember(Path::new("/Volumes/KOBOeReader"), FolderUse::ReadWrite)
        .unwrap();
    access.allow(Path::new("/Users/sid/Books")).unwrap();
    access.allow(Path::new("/Users/sid/Papers")).unwrap();
    access.allow(Path::new("/Users/sid/Books")).unwrap();
    assert_eq!(
        access.allowed().unwrap(),
        vec![
            PathBuf::from("/Users/sid/Books"),
            PathBuf::from("/Users/sid/Papers")
        ],
        "each folder once, in the order of the user"
    );
}

#[test]
fn a_folder_of_the_command_line_opens_in_another_process() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let books = Path::new("/Users/sid/Books");
    FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()))
        .allow(books)
        .unwrap();
    // The command-line program, and the process that holds the libraries, read the file.
    let fake = Arc::new(FakeBookmarks::default());
    let program = FolderAccess::new(file, fake.clone());
    assert!(program.open(&books.join("Dune.epub")));
    assert!(!program.open(Path::new("/Users/sid/Desktop/Dune.epub")));
    assert_eq!(*fake.opened.lock(), vec![books.to_owned()]);
}

#[test]
fn a_removed_folder_of_the_command_line_does_not_open_again() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let access = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let books = Path::new("/Users/sid/Books");
    access.allow(books).unwrap();
    assert!(access.open(&books.join("Dune.epub")));
    access.disallow(books).unwrap();
    assert!(access.allowed().unwrap().is_empty());
    assert!(!access.open(&books.join("Dune.epub")), "this process");
    let later = FolderAccess::new(file, Arc::new(FakeBookmarks::default()));
    assert!(!later.open(&books.join("Dune.epub")), "a later process");
}

#[test]
fn a_removed_folder_of_the_command_line_keeps_the_selection_of_the_same_folder() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let access = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let calibre = Path::new("/Users/sid/Calibre Library");
    access.remember(calibre, FolderUse::Read).unwrap();
    access.allow(calibre).unwrap();
    access.disallow(calibre).unwrap();
    let later = FolderAccess::new(file, Arc::new(FakeBookmarks::default()));
    assert!(
        later.open(&calibre.join("metadata.db")),
        "the import still reads it"
    );
}

/// An `access.json` that does not parse (a newer version wrote it, or it is damaged) stays
/// as it is: a new selection, an allowed folder, and a removal fail with the message of
/// the file, and do not replace its bookmarks with a new list.
#[test]
fn a_file_that_does_not_parse_stays() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let damaged = br#"{"folders": [{"path": "/Volumes/KOBOeReader", "bookmark": 7}]"#;
    fs::write(&file, damaged).unwrap();
    let access = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let message = ryn_text::text!("core-file-unreadable", what = "access");
    let books = Path::new("/Users/sid/Books");

    assert_eq!(
        access.remember(books, FolderUse::Read).unwrap_err().message,
        message
    );
    assert_eq!(access.allow(books).unwrap_err().message, message);
    assert_eq!(access.disallow(books).unwrap_err().message, message);
    assert_eq!(access.allowed().unwrap_err().message, message);
    access.forget(books);
    assert!(!access.open(books));
    assert_eq!(fs::read(&file).unwrap(), damaged);
}

fn reset_time() -> ryn_api::Timestamp {
    ryn_api::Timestamp::parse_rfc3339("2027-01-15T08:00:00Z").unwrap()
}

/// "Reset…" of an `access.json` that does not parse moves the file aside byte for byte. The
/// app then forgets every folder that the user allowed, and a new selection works at once
/// and after the next start (`docs/storage.md`, "A reset of a file that does not parse").
#[test]
fn a_reset_moves_a_file_that_does_not_parse_aside_and_starts_again() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let damaged = br#"{"folders": [{"path": "/Volumes/KOBOeReader", "bookmark": 7}]"#;
    fs::write(&file, damaged).unwrap();
    let access = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));

    let aside = access.reset(reset_time()).unwrap();

    assert_eq!(
        aside,
        dir.path().join("access.json.damaged-2027-01-15T08-00-00Z")
    );
    assert_eq!(fs::read(&aside).unwrap(), damaged);
    assert_eq!(access.allowed().unwrap(), Vec::<PathBuf>::new());
    let books = Path::new("/Users/sid/Books");
    access.allow(books).unwrap();
    let next_start = FolderAccess::new(file, Arc::new(FakeBookmarks::default()));
    assert_eq!(next_start.allowed().unwrap(), vec![books.to_owned()]);
    assert!(next_start.open(&books.join("a.epub")));
}

/// A reset of an `access.json` that parses is refused: the folders of the user stay.
#[test]
fn a_reset_of_a_file_that_parses_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let access = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let books = Path::new("/Users/sid/Books");
    access.allow(books).unwrap();
    let before = fs::read(&file).unwrap();

    let error = access.reset(reset_time()).unwrap_err();

    assert_eq!(error.kind, ryn_api::ErrorKind::Invalid);
    assert_eq!(fs::read(&file).unwrap(), before);
    assert_eq!(access.allowed().unwrap(), vec![books.to_owned()]);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn the_message_of_a_refused_file_names_its_folder_and_the_place_of_settings() {
    let message = no_access_message(Path::new("/Users/sid/Books"));
    assert!(message.contains("/Users/sid/Books"), "{message}");
    assert!(message.contains("Settings"), "{message}");
}

/// A key of a newer version stays in `access.json`, in the file and in an entry that did
/// not change, when the app writes the file again (`ryn_host::kept_json`).
#[test]
fn a_rewrite_of_access_json_keeps_the_keys_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let access = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    access
        .remember(Path::new("/Users/me/Calibre Library"), FolderUse::Read)
        .unwrap();
    let mut held: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    held["future"] = serde_json::json!(1);
    held["folders"][0]["future"] = serde_json::json!(2);
    fs::write(&file, serde_json::to_vec(&held).unwrap()).unwrap();
    access.allow(Path::new("/Users/me/Books")).unwrap();
    let after: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(after["future"], 1, "{after}");
    assert_eq!(after["folders"][0]["future"], 2, "{after}");
    assert_eq!(
        after["command_line"].as_array().unwrap().len(),
        1,
        "{after}"
    );
}

/// `FolderAccess` asks the system for a bookmark with the access that the feature gives: a
/// read-only one for a folder that the app only reads (a calibre library), a read-write one
/// for an e-reader and for a folder of the command-line program, where the app writes. A
/// renewal of a stale bookmark keeps its access (`docs/security.md`, "Secrets and the
/// sandbox").
#[test]
fn each_bookmark_keeps_the_access_of_its_feature() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let fake = Arc::new(FakeBookmarks::default());
    let app = FolderAccess::new(file.clone(), fake.clone());
    let calibre = Path::new("/Users/me/Calibre Library");
    let reader = Path::new("/Volumes/READER");
    let books = Path::new("/Users/me/Books");
    app.remember(calibre, FolderUse::Read).unwrap();
    app.remember(reader, FolderUse::ReadWrite).unwrap();
    app.allow(books).unwrap();
    assert_eq!(
        *fake.asked.lock(),
        vec![
            (calibre.to_owned(), FolderUse::Read),
            (reader.to_owned(), FolderUse::ReadWrite),
            (books.to_owned(), FolderUse::ReadWrite),
        ]
    );

    // The background server opens the calibre library, and the system says that the
    // bookmark is stale: the new bookmark is read-only too.
    let server_bookmarks = Arc::new(FakeBookmarks::default());
    server_bookmarks
        .stale
        .lock()
        .insert(saved_bookmark(&file, calibre).into_bytes());
    let server = FolderAccess::new(file, server_bookmarks.clone());
    assert!(server.open(&calibre.join("metadata.db")));
    assert_eq!(
        *server_bookmarks.asked.lock(),
        vec![(calibre.to_owned(), FolderUse::Read)]
    );
}

/// A calibre library of the import (a read-only bookmark) that is also a folder of the
/// command line (a read-write bookmark): the command-line program opens both bookmarks, so
/// it can write the file of `--cover-out` there.
#[test]
fn a_calibre_library_that_is_a_folder_of_the_command_line_opens_read_write() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let system = Arc::new(FakeBookmarks::default());
    let app = FolderAccess::new(file.clone(), system.clone());
    let calibre = Path::new("/Users/me/Calibre Library");
    app.remember(calibre, FolderUse::Read).unwrap();
    app.allow(calibre).unwrap();

    let program = FolderAccess::new(file, system.clone());
    assert!(program.open(&calibre.join("cover.jpg")));
    assert!(
        system
            .opened_with
            .lock()
            .contains(&(calibre.to_owned(), FolderUse::ReadWrite)),
        "{:?}",
        system.opened_with.lock()
    );
}

/// A folder of the command line inside a calibre library: a process that opened the
/// calibre library (read-only) for a path opens the folder of the command line
/// (read-write) for a path in it.
#[test]
fn a_folder_of_the_command_line_in_a_calibre_library_opens_read_write() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let system = Arc::new(FakeBookmarks::default());
    let app = FolderAccess::new(file.clone(), system.clone());
    let calibre = Path::new("/Users/me/Calibre Library");
    let covers = calibre.join("Covers");
    app.remember(calibre, FolderUse::Read).unwrap();
    app.allow(&covers).unwrap();

    let program = FolderAccess::new(file, system.clone());
    assert!(program.open(&calibre.join("metadata.db")));
    assert!(program.open(&covers.join("x.jpg")));
    assert_eq!(
        *system.opened_with.lock(),
        vec![
            (calibre.to_owned(), FolderUse::Read),
            (covers.clone(), FolderUse::ReadWrite),
        ]
    );
    // Each bookmark opens once in a process.
    assert!(program.open(&covers.join("y.jpg")));
    assert_eq!(system.opened_with.lock().len(), 2);
}

/// An `access.json` of an earlier build has entries without the access: it does not parse.
/// The app guesses no access: it opens no folder of the file, and a new selection fails with
/// the message of the file, which stays as it is. After "Reset…" the user selects the folder
/// again, and it opens.
#[test]
fn an_access_file_of_an_earlier_build_opens_nothing_until_a_reset() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let reader = Path::new("/Volumes/READER");
    let bookmark = base64::engine::general_purpose::STANDARD.encode("/Volumes/READER|0");
    let earlier = serde_json::json!({
        "folders": [{"path": reader, "bookmark": bookmark}],
        "command_line": [{"path": "/Users/me/Books", "bookmark": bookmark}],
    });
    let earlier = serde_json::to_vec(&earlier).unwrap();
    fs::write(&file, &earlier).unwrap();
    let system = Arc::new(FakeBookmarks::default());
    let access = FolderAccess::new(file.clone(), system.clone());
    let message = ryn_text::text!("core-file-unreadable", what = "access");

    assert!(!access.open(&reader.join("books")));
    assert!(system.opened.lock().is_empty(), "no bookmark opens");
    assert_eq!(
        access
            .remember(reader, FolderUse::ReadWrite)
            .unwrap_err()
            .message,
        message
    );
    assert_eq!(access.allowed().unwrap_err().message, message);
    assert_eq!(fs::read(&file).unwrap(), earlier);

    access.reset(reset_time()).unwrap();
    access.remember(reader, FolderUse::ReadWrite).unwrap();
    let later = FolderAccess::new(file, system.clone());
    assert!(later.open(&reader.join("books")));
    assert_eq!(
        *system.opened_with.lock(),
        vec![(reader.to_owned(), FolderUse::ReadWrite)]
    );
}
