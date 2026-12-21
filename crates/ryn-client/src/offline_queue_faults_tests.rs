//! The queue of changes and the offline files under a fault of the computer: a queue that
//! does not read gives the message of its fault, never "nothing waits"; a part of a line
//! that a stop left hides no change; and the start removes the temporary files that a
//! stopped process left in the folders of every server (`docs/storage.md`, "The client and
//! the server", "Temporary files").

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

fn word(term: &str) -> Queued {
    Queued::Word {
        term: term.into(),
        library: LibraryId("library".into()),
        book: BookId(1),
    }
}

/// The offline files of the server "server" in the app folder `app`.
fn offline_in(app: &Path) -> Offline {
    fs::create_dir_all(app).unwrap();
    let offline = Offline::new(app.join("Offline"));
    offline.set_server(Some("server"));
    offline
}

fn queue_file(app: &Path) -> PathBuf {
    app.join("Offline/server/queue.jsonl")
}

#[test]
fn no_queue_file_is_no_change() {
    let base = tempfile::tempdir().unwrap();
    let offline = offline_in(&base.path().join("app"));

    assert_eq!(offline.read_pending().unwrap(), PendingChanges::default());
}

#[test]
fn a_queue_whose_app_folder_is_gone_gives_the_fault() {
    let base = tempfile::tempdir().unwrap();
    let app = base.path().join("app");
    let offline = offline_in(&app);
    offline.push(&word("harbour")).unwrap();
    fs::rename(&app, base.path().join("away")).unwrap();

    let pending = offline.read_pending().unwrap_err();
    let sent = AtomicUsize::new(0);
    let flushed = offline.flush_with(&|_, _, _| {
        sent.fetch_add(1, Ordering::SeqCst);
        Ok(None)
    });

    assert_eq!(pending.message, Fault::FolderGone.message());
    assert_eq!(flushed.unwrap_err().message, Fault::FolderGone.message());
    assert_eq!(sent.load(Ordering::SeqCst), 0);
    assert!(!app.exists(), "the app folder was made again");
}

#[cfg(unix)]
#[test]
fn a_queue_that_does_not_read_gives_the_fault() {
    use std::os::unix::fs::PermissionsExt as _;
    let base = tempfile::tempdir().unwrap();
    let app = base.path().join("app");
    let offline = offline_in(&app);
    offline.push(&word("harbour")).unwrap();
    let file = queue_file(&app);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();

    let pending = offline.read_pending();

    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    // SAFETY: geteuid has no preconditions.
    if unsafe { libc::geteuid() } == 0 {
        // The superuser reads a file without permission: no fault.
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    assert_eq!(pending.unwrap_err().message, Fault::NoAccess.message());
    assert_eq!(offline.read_pending().unwrap().words, 1);
}

#[test]
fn a_part_of_a_line_that_a_stop_left_hides_no_change() {
    let base = tempfile::tempdir().unwrap();
    let app = base.path().join("app");
    let offline = offline_in(&app);
    offline.push(&word("harbour")).unwrap();
    // A stop in the middle of an append: half a line, cut in the middle of a character.
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(queue_file(&app))
        .unwrap();
    file.write_all(b"{\"kind\":\"word\",\"term\":\"caf\xc3")
        .unwrap();
    drop(file);

    assert_eq!(offline.read_pending().unwrap().words, 1);
    offline.push(&word("lighthouse")).unwrap();

    assert_eq!(offline.read_pending().unwrap().words, 2);
    assert_eq!(offline.queued(), [word("harbour"), word("lighthouse")]);
}

/// A change of a newer version of the app (a line of JSON that this version does not know)
/// stays in the queue, and the flush stops at it: the changes after it wait behind it, in
/// their order. The flush gives the message of the newer change. A later flush stops at
/// the same change again.
#[test]
fn a_change_of_a_newer_version_stays_and_the_flush_stops_at_it() {
    let base = tempfile::tempdir().unwrap();
    let app = base.path().join("app");
    let offline = offline_in(&app);
    offline.push(&word("harbour")).unwrap();
    let newer = r#"{"kind":"tide","library":"library","book":1,"n":"0123456789abcdef"}"#;
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(queue_file(&app))
        .unwrap();
    file.write_all(format!("{newer}\n").as_bytes()).unwrap();
    drop(file);
    offline.push(&word("lighthouse")).unwrap();
    let send = |sent: &std::sync::Mutex<Vec<Queued>>| {
        offline.flush_with(&|change, _, _| {
            sent.lock().unwrap().push(change.clone());
            Ok(None)
        })
    };

    let sent = std::sync::Mutex::new(Vec::new());
    let flushed = send(&sent);

    assert_eq!(flushed.unwrap_err().message, text!("client-queue-newer"));
    assert_eq!(sent.into_inner().unwrap(), [word("harbour")]);
    let queue = fs::read_to_string(queue_file(&app)).unwrap();
    let lines: Vec<&str> = queue.lines().collect();
    assert_eq!(lines.len(), 2, "{queue}");
    assert_eq!(lines[0], newer);
    assert_eq!(offline.queued(), [word("lighthouse")]);

    let again = std::sync::Mutex::new(Vec::new());
    assert_eq!(
        send(&again).unwrap_err().message,
        text!("client-queue-newer")
    );
    assert!(again.into_inner().unwrap().is_empty());
    assert_eq!(fs::read_to_string(queue_file(&app)).unwrap(), queue);
}

/// A part of a line that a stop of the process left is not JSON: no version of the app
/// wrote it as a change. It does not stop the flush, and the changes after it go.
#[test]
fn a_part_of_a_line_that_a_stop_left_does_not_stop_the_flush() {
    let base = tempfile::tempdir().unwrap();
    let app = base.path().join("app");
    let offline = offline_in(&app);
    offline.push(&word("harbour")).unwrap();
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(queue_file(&app))
        .unwrap();
    file.write_all(b"{\"kind\":\"word\",\"term\":\"caf\xc3")
        .unwrap();
    drop(file);
    offline.push(&word("lighthouse")).unwrap();

    let sent = std::sync::Mutex::new(Vec::new());
    offline
        .flush_with(&|change, _, _| {
            sent.lock().unwrap().push(change.clone());
            Ok(None)
        })
        .unwrap();

    assert_eq!(
        sent.into_inner().unwrap(),
        [word("harbour"), word("lighthouse")]
    );
    assert!(!queue_file(&app).exists());
}

#[test]
fn the_start_sweeps_the_folders_of_every_server() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("app/Offline");
    let book = root.join("other/library/books/1");
    let details = root.join("shown/library/details");
    fs::create_dir_all(&book).unwrap();
    fs::create_dir_all(&details).unwrap();
    // A process ID above the limit of Linux and macOS: the process no longer runs.
    let stopped_copy = book.join(".book.epub.99999999-1a.tmp");
    let stopped_list = root.join("other/.libraries.json.99999999-1b.tmp");
    let stopped_detail = details.join(".1.json.99999999-1c.tmp");
    let own = book.join(ryn_api::fs_temp::temporary_name("detail.json"));
    for file in [&stopped_copy, &stopped_list, &stopped_detail, &own] {
        fs::write(file, b"part").unwrap();
    }
    let offline = Offline::new(root);

    offline.sweep_all();

    assert!(!stopped_copy.exists(), "a copy of a stopped process stayed");
    assert!(!stopped_list.exists(), "a list of a stopped process stayed");
    assert!(
        !stopped_detail.exists(),
        "a detail of a stopped process stayed"
    );
    assert!(own.exists(), "the file of a process that runs went");
}

/// A queue that does not read (a disk error) may hold a page turn of this Mac that is
/// newer than the place on the server: the copy keeps its place, and the older place of
/// the server does not take its room. The memory file of this process opens, and its read
/// fails with a disk error.
#[cfg(target_os = "linux")]
#[test]
fn a_queue_that_does_not_read_keeps_the_place_of_the_copy() {
    let base = tempfile::tempdir().unwrap();
    let app = base.path().join("app");
    let offline = offline_in(&app);
    let library = LibraryId("library".into());
    let book = BookId(1);
    let dir = app.join("Offline/server/library/books/1");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("book.epub"), b"the kept copy").unwrap();
    let here = ReadingPosition {
        chapter: "ch2.xhtml".into(),
        offset: 900,
    };
    offline
        .push(&Queued::Position {
            library: library.clone(),
            book,
            position: here.clone(),
            at: None,
        })
        .unwrap();
    offline.remember_position(&library, book, &here);
    let file = queue_file(&app);
    fs::rename(&file, file.with_extension("kept")).unwrap();
    let memory = PathBuf::from(format!("/proc/{}/mem", std::process::id()));
    std::os::unix::fs::symlink(&memory, &file).unwrap();

    let server = ReadingPosition {
        chapter: "ch1.xhtml".into(),
        offset: 10,
    };
    offline.remember_server_position(&library, book, &server);

    let kept: ReadingPosition =
        serde_json::from_slice(&fs::read(dir.join("position.json")).unwrap()).unwrap();
    assert_eq!(
        kept, here,
        "an older place of the server took the place of the copy"
    );
}
