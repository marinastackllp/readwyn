use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use super::*;

#[derive(Default)]
struct FakeBookmarks {
    gone: Mutex<HashSet<PathBuf>>,
    moved: Mutex<HashMap<PathBuf, PathBuf>>,
    waits_for_a_second_open: bool,
    stale: Mutex<HashSet<Vec<u8>>>,
    opened: Mutex<Vec<PathBuf>>,
    made: Mutex<u32>,
    asked: Mutex<Vec<(PathBuf, FolderUse)>>,
    access: Mutex<HashMap<Vec<u8>, FolderUse>>,
    opened_with: Mutex<Vec<(PathBuf, FolderUse)>>,
    connected: Mutex<HashMap<PathBuf, String>>,
    made_on: Mutex<HashMap<Vec<u8>, String>>,
}

impl FakeBookmarks {
    fn connect(&self, mount: &Path, volume: &str) {
        self.connected
            .lock()
            .insert(mount.to_owned(), volume.to_owned());
    }
}

impl Bookmarks for FakeBookmarks {
    fn create(&self, folder: &Path, with: FolderUse) -> ApiResult<Vec<u8>> {
        self.asked.lock().push((folder.to_owned(), with));
        let mut made = self.made.lock();
        let bookmark = format!("{}|{made}", folder.display()).into_bytes();
        *made += 1;
        self.access.lock().insert(bookmark.clone(), with);
        if let Some(volume) = self.volume(folder) {
            self.made_on.lock().insert(bookmark.clone(), volume);
        }
        Ok(bookmark)
    }

    fn open(&self, bookmark: &[u8], started: &[PathBuf]) -> Option<Opened> {
        let text = String::from_utf8(bookmark.to_vec()).unwrap();
        let folder = PathBuf::from(text.rsplit_once('|').unwrap().0);
        if self.gone.lock().contains(&folder) {
            return None;
        }
        let folder = self.moved.lock().get(&folder).cloned().unwrap_or(folder);
        if let Some(volume) = self.made_on.lock().get(bookmark)
            && self.volume(&folder).as_ref() != Some(volume)
        {
            return None;
        }
        let stale = self.stale.lock().contains(bookmark);
        if started.contains(&folder) {
            return Some(Opened { folder, stale });
        }
        self.opened.lock().push(folder.clone());
        if let Some(with) = self.access.lock().get(bookmark) {
            self.opened_with.lock().push((folder.clone(), *with));
        }
        let limit = Instant::now() + Duration::from_millis(100);
        while self.waits_for_a_second_open && self.opened.lock().len() < 2 && Instant::now() < limit
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        Some(Opened { folder, stale })
    }

    fn volume(&self, folder: &Path) -> Option<String> {
        self.connected.lock().get(folder).cloned()
    }
}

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

#[test]
fn a_stale_bookmark_is_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let app = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
    let books = Path::new("/Users/me/Books");
    app.remember(books, FolderUse::Read).unwrap();
    app.allow(books).unwrap();
    let old = saved_bookmark(&file, books);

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

    let later = FolderAccess::new(file.clone(), fake.clone());
    assert!(later.open(books));
    assert_eq!(*fake.made.lock(), 11);
}

#[test]
fn a_renewed_bookmark_does_not_open_again() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(FakeBookmarks::default());
    let file = dir.path().join("access.json");
    let books = Path::new("/Users/me/Books");
    let app = FolderAccess::new(file.clone(), fake.clone());
    app.remember(books, FolderUse::Read).unwrap();
    let old = saved_bookmark(&file, books);
    fake.stale.lock().insert(old.clone().into_bytes());

    let server = FolderAccess::new(file.clone(), fake.clone());
    assert!(server.open(books));
    assert_ne!(saved_bookmark(&file, books), old);
    assert!(server.open(books));
    assert_eq!(*fake.opened.lock(), [books]);
}

struct MovedFolder {
    _dir: tempfile::TempDir,
    fake: Arc<FakeBookmarks>,
    server: FolderAccess,
    old: PathBuf,
    new: PathBuf,
}

impl MovedFolder {
    fn after_a_refused_open() -> MovedFolder {
        let dir = tempfile::tempdir().unwrap();
        let fake = Arc::new(FakeBookmarks::default());
        let file = dir.path().join("access.json");
        let (old, new) = (dir.path().join("Calibre"), dir.path().join("Calibre old"));
        fs::create_dir(&old).unwrap();
        let app = FolderAccess::new(file.clone(), fake.clone());
        app.remember(&old, FolderUse::Read).unwrap();
        let folder = MovedFolder {
            server: FolderAccess::new(file, fake.clone()),
            _dir: dir,
            fake,
            old,
            new,
        };
        fs::rename(&folder.old, &folder.new).unwrap();
        let (from, to) = (folder.old.clone(), folder.new.clone());
        folder.fake.moved.lock().insert(from, to);
        assert!(!folder.server.open(&folder.old));
        folder
    }

    fn move_back(&self) {
        fs::rename(&self.new, &self.old).unwrap();
        self.fake.moved.lock().clear();
    }

    fn opens_with_one_start_of_each_place(&self) {
        for _ in 0..3 {
            assert!(self.server.open(&self.old), "the folder is back");
        }
        assert_eq!(
            *self.fake.opened.lock(),
            [self.new.clone(), self.old.clone()]
        );
    }
}

#[test]
fn the_bookmark_of_a_moved_folder_starts_once_for_each_place() {
    let folder = MovedFolder::after_a_refused_open();
    for _ in 0..3 {
        assert!(!folder.server.open(&folder.old));
    }
    assert_eq!(
        *folder.fake.opened.lock(),
        std::slice::from_ref(&folder.new)
    );
    folder.move_back();
    folder.opens_with_one_start_of_each_place();
}

#[test]
fn a_folder_that_is_back_opens_while_a_new_folder_has_its_other_name() {
    let folder = MovedFolder::after_a_refused_open();
    folder.move_back();
    fs::create_dir(&folder.new).unwrap();
    folder.opens_with_one_start_of_each_place();
}

#[test]
fn a_copy_at_the_path_opens_while_the_moved_folder_stays() {
    let folder = MovedFolder::after_a_refused_open();
    fs::create_dir(&folder.old).unwrap();
    // macOS resolves the bookmark to the folder at its path first.
    folder.fake.moved.lock().clear();
    folder.opens_with_one_start_of_each_place();
}

#[test]
fn a_moved_folder_whose_disk_goes_and_comes_starts_once() {
    let folder = MovedFolder::after_a_refused_open();
    for _ in 0..4 {
        folder.fake.gone.lock().insert(folder.old.clone());
        assert!(!folder.server.open(&folder.old));
        folder.fake.gone.lock().clear();
        assert!(!folder.server.open(&folder.old));
    }
    assert_eq!(
        *folder.fake.opened.lock(),
        std::slice::from_ref(&folder.new)
    );
}

#[test]
fn a_folder_that_is_gone_starts_once_when_it_is_back() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(FakeBookmarks::default());
    let file = dir.path().join("access.json");
    let books = Path::new("/Users/me/Books");
    let app = FolderAccess::new(file.clone(), fake.clone());
    app.remember(books, FolderUse::Read).unwrap();
    fake.gone.lock().insert(books.to_owned());

    let server = FolderAccess::new(file, fake.clone());
    assert!(!server.open(books));
    assert!(fake.opened.lock().is_empty());
    fake.gone.lock().clear();
    for _ in 0..3 {
        assert!(server.open(books));
    }
    assert_eq!(*fake.opened.lock(), [books]);
}

#[test]
fn many_calls_during_a_renewal_start_each_bookmark_once() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(FakeBookmarks::default());
    let file = dir.path().join("access.json");
    let books = Path::new("/Users/me/Books");
    let app = FolderAccess::new(file.clone(), fake.clone());
    app.remember(books, FolderUse::Read).unwrap();
    app.allow(books).unwrap();
    let read = saved_bookmark(&file, books).into_bytes();
    fake.stale.lock().insert(read);

    let server = FolderAccess::new(file, fake.clone());
    std::thread::scope(|threads| {
        for _ in 0..8 {
            threads.spawn(|| {
                for _ in 0..5 {
                    assert!(server.open(books));
                }
            });
        }
    });
    assert_eq!(*fake.opened.lock(), [books, books]);
}

struct DiskThatWaits {
    fake: Arc<FakeBookmarks>,
    disk: PathBuf,
    asked: std::sync::mpsc::SyncSender<()>,
    answer: Mutex<std::sync::mpsc::Receiver<()>>,
}

impl Bookmarks for DiskThatWaits {
    fn create(&self, folder: &Path, with: FolderUse) -> ApiResult<Vec<u8>> {
        self.fake.create(folder, with)
    }

    fn open(&self, bookmark: &[u8], started: &[PathBuf]) -> Option<Opened> {
        if bookmark.starts_with(self.disk.as_os_str().as_encoded_bytes()) {
            self.asked.send(()).unwrap();
            let limit = Duration::from_secs(10);
            self.answer.lock().recv_timeout(limit).unwrap();
        }
        self.fake.open(bookmark, started)
    }
}

#[test]
fn a_disk_that_does_not_answer_blocks_no_other_folder_and_no_removal() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(FakeBookmarks::default());
    let file = dir.path().join("access.json");
    let (slow, fast) = (Path::new("/Volumes/Slow"), Path::new("/Users/me/Books"));
    let app = FolderAccess::new(file.clone(), fake.clone());
    app.allow(slow).unwrap();
    app.allow(fast).unwrap();

    let (asked, is_asked) = std::sync::mpsc::sync_channel(1);
    let (answers, answer) = std::sync::mpsc::sync_channel(1);
    let disk = DiskThatWaits {
        fake: fake.clone(),
        disk: slow.to_owned(),
        asked,
        answer: Mutex::new(answer),
    };
    let server = FolderAccess::new(file, Arc::new(disk));
    std::thread::scope(|threads| {
        let call = threads.spawn(|| server.open(slow));
        is_asked.recv().unwrap();
        assert!(server.open(fast));
        server.disallow(slow).unwrap();
        assert!(!server.open(slow));
        answers.send(()).unwrap();
        assert!(call.join().unwrap());
    });
    assert_eq!(*fake.opened.lock(), [fast, slow]);
}

#[test]
fn two_calls_at_the_same_time_open_a_bookmark_once() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(FakeBookmarks {
        waits_for_a_second_open: true,
        ..FakeBookmarks::default()
    });
    let file = dir.path().join("access.json");
    let books = Path::new("/Users/me/Books");
    let app = FolderAccess::new(file.clone(), fake.clone());
    app.remember(books, FolderUse::Read).unwrap();

    let server = FolderAccess::new(file, fake.clone());
    std::thread::scope(|threads| {
        let calls = [(); 2].map(|()| threads.spawn(|| server.open(books)));
        for call in calls {
            assert!(call.join().unwrap());
        }
    });
    assert_eq!(*fake.opened.lock(), [books]);
}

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

    let program = FolderAccess::new(file.clone(), system.clone());
    assert!(program.open(&calibre.join("metadata.db")));
    assert!(program.open(&covers.join("x.jpg")));
    assert_eq!(
        *system.opened_with.lock(),
        vec![
            (calibre.to_owned(), FolderUse::Read),
            (covers.clone(), FolderUse::ReadWrite),
        ]
    );
    assert!(program.open(&covers.join("y.jpg")));
    assert_eq!(system.opened_with.lock().len(), 2);

    app.allow(calibre).unwrap();
    system.opened_with.lock().clear();
    let program = FolderAccess::new(file, system.clone());
    assert!(program.open(&calibre.join("cover.jpg")));
    let opened = system.opened_with.lock().clone();
    let whole = (calibre.to_owned(), FolderUse::ReadWrite);
    assert!(opened.contains(&whole), "the library itself: {opened:?}");
}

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

#[test]
fn a_path_with_two_dots_opens_its_allowed_folder() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let books = Path::new("/Users/sid/Books");
    FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()))
        .allow(books)
        .unwrap();
    let program = FolderAccess::new(file, Arc::new(FakeBookmarks::default()));
    assert!(program.open(Path::new("/Users/sid/Work/../Books/Dune.epub")));
    assert!(!program.open(Path::new("/Users/sid/Work/../Desktop/Dune.epub")));
}

#[cfg(unix)]
#[test]
fn a_path_through_a_link_in_a_folder_of_this_run_opens_the_folder_behind_it() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let (books, comics) = (dir.path().join("Books"), dir.path().join("Comics"));
    fs::create_dir(&books).unwrap();
    fs::create_dir(&comics).unwrap();
    std::os::unix::fs::symlink(&comics, books.join("link")).unwrap();
    FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()))
        .allow(&comics)
        .unwrap();
    let fake = Arc::new(FakeBookmarks::default());
    let app = FolderAccess::new(file, fake.clone());
    app.allow(&books).unwrap();
    assert!(app.open(&books.join("link/a.cbz")));
    assert_eq!(*fake.opened.lock(), vec![comics]);
}

#[cfg(unix)]
#[test]
fn a_path_through_a_link_opens_the_allowed_folder_behind_it() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let books = dir.path().join("Books");
    let link = dir.path().join("link");
    fs::create_dir(&books).unwrap();
    fs::write(books.join("Dune.epub"), "").unwrap();
    std::os::unix::fs::symlink(&books, &link).unwrap();
    for (allowed, used) in [(&books, &link), (&link, &books)] {
        let _ = fs::remove_file(&file);
        let app = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
        app.allow(allowed).unwrap();
        assert!(app.open(&used.join("Dune.epub")), "the same process");
        let program = FolderAccess::new(file.clone(), Arc::new(FakeBookmarks::default()));
        assert!(program.open(&used.join("Dune.epub")), "{used:?}");
        assert!(program.open(&used.join("new cover.png")), "{used:?}");
        assert!(!program.open(&dir.path().join("Papers/Dune.epub")));
    }
}

#[test]
fn another_ereader_at_the_same_path_is_not_open_in_the_same_run() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(FakeBookmarks::default());
    let app = FolderAccess::new(dir.path().join("access.json"), fake.clone());
    let reader = Path::new("/Volumes/READER");
    fake.connect(reader, "A");
    app.remember(reader, FolderUse::ReadWrite).unwrap();
    assert!(app.open(reader));

    fake.connect(reader, "B");
    assert!(!app.open(reader), "the user did not select this one");
    app.remember(reader, FolderUse::ReadWrite).unwrap();
    assert!(app.open(&reader.join("books")));
    fake.connect(reader, "A");
    assert!(app.open(reader), "the first one again");
}

#[test]
fn each_ereader_at_one_path_keeps_its_access_in_later_runs() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let fake = Arc::new(FakeBookmarks::default());
    let reader = Path::new("/Volumes/READER");
    let next_run = || FolderAccess::new(file.clone(), fake.clone());
    fake.connect(reader, "A");
    next_run().remember(reader, FolderUse::ReadWrite).unwrap();
    fake.connect(reader, "B");
    let second = next_run();
    assert!(!second.open(reader));
    second.remember(reader, FolderUse::ReadWrite).unwrap();
    for id in ["A", "B"] {
        fake.connect(reader, id);
        assert!(next_run().open(reader), "{id}");
    }
    let run = next_run();
    for id in ["A", "C", "B"] {
        fake.connect(reader, id);
        assert_eq!(run.open(reader), id != "C", "{id}");
    }
}

#[test]
fn each_disk_at_one_path_keeps_its_access_for_the_command_line() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("access.json");
    let fake = Arc::new(FakeBookmarks::default());
    let disk = Path::new("/Volumes/USB");
    let next_run = || FolderAccess::new(file.clone(), fake.clone());
    for id in ["A", "B"] {
        fake.connect(disk, id);
        next_run().allow(disk).unwrap();
    }
    for id in ["A", "B"] {
        fake.connect(disk, id);
        assert!(next_run().open(&disk.join("Dune.epub")), "{id}");
    }
    assert_eq!(next_run().allowed().unwrap(), vec![disk.to_owned()]);
    next_run().disallow(disk).unwrap();
    for id in ["A", "B"] {
        fake.connect(disk, id);
        assert!(!next_run().open(&disk.join("Dune.epub")), "{id}");
    }
}
