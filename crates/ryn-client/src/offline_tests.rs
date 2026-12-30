use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

use super::*;
use ryn_api::HighlightColor;
use ryn_api::fs_retry::test_holds::hold;
use ryn_test_rules::waits::until_the_other_threads_wait;

pub(super) fn offline(dir: &Path) -> Offline {
    let offline = Offline::new(dir.to_owned());
    offline.set_server(Some("server"));
    offline
}

pub(super) fn library() -> LibraryId {
    LibraryId("library".into())
}

pub(super) fn word(term: &str) -> Queued {
    Queued::Word {
        term: term.into(),
        library: library(),
        book: BookId(1),
        at: None,
    }
}

fn highlight(local_id: &str) -> Queued {
    Queued::Highlight {
        library: library(),
        book: BookId(1),
        local_id: local_id.into(),
        highlight: NewHighlight {
            chapter: 0,
            start: 0,
            end: 5,
            color: HighlightColor::Yellow,
            note: None,
        },
        annotation: Box::new(Annotation {
            id: local_id.into(),
            source: SOURCE_MAC.into(),
            color: HighlightColor::Yellow,
            kind: ryn_api::AnnotationKind::Highlight,
            text: "Fear.".into(),
            note: None,
            chapter_title: None,
            chapter_index: Some(0),
            chapter_progress: 0.0,
            created: None,
            modified: None,
            context: None,
            anchor: None,
            location: None,
            page: None,
        }),
    }
}

fn down() -> ApiError {
    ApiError::new(ErrorKind::Network, "The other Mac cannot be reached.")
}

pub(super) fn row(id: u64, title: &str, authors: &[&str], series: Option<&str>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: authors.iter().map(|a| (*a).to_owned()).collect(),
        series: series.map(|name| ryn_api::SeriesRef {
            name: name.into(),
            index: 1.0,
        }),
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: ryn_api::Timestamp(0),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

#[test]
fn the_offline_search_folds_and_searches_as_the_library_search_does() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    offline.remember_rows(
        &library(),
        &BookQuery::default(),
        &[
            row(1, "Ὀδυσσεύς", &["Ὅμηρος"], None),
            row(2, "Dune", &["Frank Herbert"], Some("Dune Chronicles")),
            row(3, "Emma", &["Jane Austen"], None),
            row(4, "Villette", &["Charlotte Brontë"], None),
        ],
    );
    let found = |text: &str| -> Vec<u64> {
        let mut query = BookQuery::default();
        query.filter.text = Some(text.into());
        offline
            .rows(&library(), &query)
            .unwrap()
            .iter()
            .map(|r| r.id.0)
            .collect()
    };
    // A final sigma finds a medial sigma, and the other way round.
    assert_eq!(found("ὀδυσσεύσ"), [1]);
    assert_eq!(found("ὈΔΥΣΣΕΎΣ"), [1]);
    assert_eq!(found("Ὅμηρος"), [1]);
    assert_eq!(found("chronicles"), [2]);
    assert_eq!(found("  emma "), [3]);
    assert_eq!(found("bronte"), [4]);
    assert_eq!(found("BRONTË"), [4]);
    assert_eq!(found("herbert dune"), [2]);
    assert_eq!(found("chronicles FRANK"), [2]);
    assert!(found("herbert emma").is_empty());
    assert_eq!(found("   ").len(), 4);
}

#[test]
fn a_flush_of_many_changes_rewrites_the_queue_a_few_times() {
    const CHANGES: usize = BATCH * 4;
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let changes: Vec<Queued> = (0..CHANGES)
        .map(|i| Queued::Position {
            library: library(),
            book: BookId(1),
            position: ReadingPosition {
                chapter: "c.xhtml".into(),
                offset: i as u32,
            },
            at: None,
        })
        .collect();
    offline.push_all(&changes).unwrap();
    let sent = AtomicUsize::new(0);
    offline
        .flush_with(&|change, _, _| {
            if matches!(change, Queued::Position { .. }) {
                sent.fetch_add(1, Ordering::SeqCst);
            }
            Ok((None, ChangedNote::default()))
        })
        .unwrap();
    assert_eq!(sent.load(Ordering::SeqCst), CHANGES);
    assert!(offline.queued().is_empty());
    let rewrites = offline.writes.queue.load(Ordering::SeqCst);
    assert!(rewrites <= 6, "{rewrites} rewrites");
}

#[test]
fn a_change_that_reached_the_server_is_not_sent_again_after_a_stop() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let progress = Queued::Progress {
        library: library(),
        book: BookId(1),
        percent: 50.0,
        at: None,
    };
    let status = Queued::Status {
        library: library(),
        book: BookId(1),
        status: Some(ReadingStatus::Read),
        at: None,
    };
    let position = Queued::Position {
        library: library(),
        book: BookId(1),
        position: ReadingPosition {
            chapter: "c.xhtml".into(),
            offset: 7,
        },
        at: None,
    };
    for change in [&progress, &status, &position] {
        offline.push(change).unwrap();
    }
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        offline.flush_with(&|change, _, _| {
            if matches!(change, Queued::Position { .. }) {
                panic!("the app stops");
            }
            Ok((None, ChangedNote::default()))
        })
    }));
    assert!(stopped.is_err());
    drop(offline);

    let offline = super::tests::offline(dir.path());
    let sent = Mutex::new(Vec::new());
    offline
        .flush_with(&|change, _, _| {
            sent.lock().unwrap().push(change.clone());
            Ok((None, ChangedNote::default()))
        })
        .unwrap();
    assert_eq!(sent.into_inner().unwrap(), [position]);
    assert!(offline.queued().is_empty());
}

#[test]
fn a_highlight_that_reached_the_server_is_not_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    offline.push(&highlight("local-1")).unwrap();
    offline
        .push(&Queued::Delete {
            library: library(),
            book: BookId(1),
            id: "local-1".into(),
        })
        .unwrap();
    offline
        .write_json(
            &offline.ids_file().unwrap(),
            &HashMap::from([("local-1".to_owned(), "server-1".to_owned())]),
        )
        .unwrap();
    let sent = Mutex::new(Vec::new());
    offline
        .flush_with(&|change, _, id_of| {
            match change {
                Queued::Highlight { .. } => panic!("the highlight is made twice"),
                Queued::Delete { id, .. } => sent.lock().unwrap().push(id_of(id)),
                _ => {}
            }
            Ok((None, ChangedNote::default()))
        })
        .unwrap();
    assert_eq!(sent.into_inner().unwrap(), ["server-1"]);
}

#[test]
fn a_status_of_many_books_writes_the_list_once() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let rows: Vec<BookRow> = (1..=50)
        .map(|id| row(id, "Title", &["Author"], None))
        .collect();
    offline.remember_rows(&library(), &BookQuery::default(), &rows);
    let books: Vec<BookId> = rows.iter().map(|r| r.id).collect();
    offline
        .queue_statuses(&library(), &books, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(offline.writes.rows.load(Ordering::SeqCst), 1);
    let rows = offline.rows(&library(), &BookQuery::default()).unwrap();
    assert!(rows.iter().all(|r| r.status == Some(ReadingStatus::Read)));
    assert_eq!(offline.queued().len(), 50);
    assert_eq!(offline.pending().books, 50);
}

#[test]
fn a_change_queued_while_a_flush_runs_is_not_lost() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    offline.push(&word("first")).unwrap();
    let sent = Mutex::new(Vec::new());
    offline
        .flush_with(&|change, _, _| {
            if let Queued::Word { term, .. } = change {
                if term == "first" {
                    offline.push(&word("second")).unwrap();
                }
                sent.lock().unwrap().push(term.clone());
            }
            Ok((None, ChangedNote::default()))
        })
        .unwrap();
    let sent = sent.into_inner().unwrap();
    assert!(
        sent.contains(&"second".to_owned()) || offline.queued().contains(&word("second")),
        "sent {sent:?}, queued {:?}",
        offline.queued()
    );
}

#[test]
fn two_flushes_at_once_send_each_change_once() {
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    offline.push(&highlight("local-1")).unwrap();
    let count = AtomicUsize::new(0);
    let (entered, first_entered) = mpsc::channel();
    let (go, wait) = mpsc::channel::<()>();
    let wait = Mutex::new(wait);
    let send = |_: &Queued,
                _: &str,
                _: &dyn Fn(&str) -> String|
     -> ApiResult<(Option<String>, ChangedNote)> {
        let n = count.fetch_add(1, Ordering::SeqCst);
        if n == 0 {
            entered.send(()).unwrap();
            wait.lock().unwrap().recv().unwrap();
        }
        Ok((Some(format!("server-{n}")), ChangedNote::default()))
    };
    thread::scope(|s| {
        let first = s.spawn(|| offline.flush_with(&send));
        first_entered.recv().unwrap();
        let second = s.spawn(|| offline.flush_with(&send));
        until_the_other_threads_wait();
        go.send(()).unwrap();
        first.join().unwrap().unwrap();
        second.join().unwrap().unwrap();
    });
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert!(offline.queued().is_empty());
}

#[test]
fn a_highlight_keeps_its_server_id_after_a_flush_that_stops() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    offline.push(&highlight("local-1")).unwrap();
    offline
        .push(&Queued::Progress {
            library: library(),
            book: BookId(1),
            percent: 0.5,
            at: None,
        })
        .unwrap();
    offline
        .push(&Queued::Update {
            library: library(),
            book: BookId(1),
            id: "local-1".into(),
            change: HighlightChange::both(Some("A note".into()), HighlightColor::Blue),
        })
        .unwrap();
    offline
        .push(&Queued::Delete {
            library: library(),
            book: BookId(1),
            id: "local-1".into(),
        })
        .unwrap();
    let error = offline
        .flush_with(&|change, _, _| match change {
            Queued::Highlight { .. } => Ok((Some("server-1".into()), ChangedNote::default())),
            _ => Err(down()),
        })
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Network);

    let offline = super::tests::offline(dir.path());
    let sent = Mutex::new(Vec::new());
    offline
        .flush_with(&|change, _, id_of| {
            match change {
                Queued::Highlight { .. } => panic!("the highlight is made twice"),
                Queued::Update { id, .. } => sent.lock().unwrap().push(("update", id_of(id))),
                Queued::Delete { id, .. } => sent.lock().unwrap().push(("delete", id_of(id))),
                _ => {}
            }
            Ok((None, ChangedNote::default()))
        })
        .unwrap();
    assert_eq!(
        sent.into_inner().unwrap(),
        [
            ("update", "server-1".to_owned()),
            ("delete", "server-1".to_owned())
        ]
    );
    assert!(offline.queued().is_empty());
}

fn left_by_a_stopped_process(name: &str) -> String {
    format!(".{name}.999999999-1a.tmp")
}

#[test]
fn the_temporary_files_of_a_stopped_process_go_when_the_folder_of_the_server_opens() {
    let dir = tempfile::tempdir().unwrap();
    let server = dir.path().join("server");
    let details = server.join("library").join("details");
    let book = server.join("library").join("books").join("1");
    fs::create_dir_all(&details).unwrap();
    fs::create_dir_all(&book).unwrap();
    let left = [
        server.join(left_by_a_stopped_process("libraries.json")),
        server
            .join("library")
            .join(left_by_a_stopped_process("rows.json")),
        details.join(left_by_a_stopped_process("1.json")),
        book.join(left_by_a_stopped_process("book.epub")),
    ];
    for file in &left {
        fs::write(file, b"part").unwrap();
    }
    let own = details.join(ryn_api::fs_temp::temporary_name("2.json"));
    fs::write(&own, b"part").unwrap();

    let offline = offline(dir.path());

    for file in &left {
        assert!(!file.exists(), "{} is left", file.display());
    }
    assert!(own.exists());
    assert!(offline.queued().is_empty());
}

#[test]
fn a_change_of_a_highlight_in_the_queue_keeps_only_its_fields() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let file = offline.queue_file().unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        &file,
        concat!(
            r#"{"kind":"update","library":"library","book":1,"id":"h","note":null,"#,
            r#""color":"blue","n":"1"}"#,
            "\n"
        ),
    )
    .unwrap();
    offline
        .push(&Queued::Update {
            library: library(),
            book: BookId(1),
            id: "h".into(),
            change: HighlightChange::color(HighlightColor::Pink),
        })
        .unwrap();
    assert_eq!(
        offline.queued(),
        vec![
            Queued::Update {
                library: library(),
                book: BookId(1),
                id: "h".into(),
                change: HighlightChange::both(None, HighlightColor::Blue),
            },
            Queued::Update {
                library: library(),
                book: BookId(1),
                id: "h".into(),
                change: HighlightChange::color(HighlightColor::Pink),
            },
        ]
    );
}

#[test]
fn a_line_of_a_newer_version_keeps_its_time() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let file = offline.queue_file().unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let line = concat!(
        r#"{"kind":"progress","library":"library","book":1,"percent":40.0,"#,
        r#""at":1800000000000,"from_a_newer_version":true,"n":"1"}"#,
        "\n"
    );
    fs::write(&file, line).unwrap();
    assert_eq!(
        offline.read_queued().unwrap(),
        [Queued::Progress {
            library: library(),
            book: BookId(1),
            percent: 40.0,
            at: Some(ryn_api::Timestamp(1_800_000_000_000)),
        }]
    );
}

#[test]
fn a_queued_page_turn_and_status_hold_their_time() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let place = ReadingPosition {
        chapter: "c.xhtml".into(),
        offset: 9,
    };
    let before = ryn_api::Timestamp::now();
    offline
        .queue_position(&library(), BookId(1), &place)
        .unwrap();
    offline.queue_progress(&library(), BookId(1), 50.0).unwrap();
    offline
        .queue_status(&library(), BookId(1), Some(ReadingStatus::Read))
        .unwrap();
    let after = ryn_api::Timestamp::now();
    let queued = offline.read_queued().unwrap();
    let dated: Vec<_> = queued
        .iter()
        .filter(|change| !matches!(change, Queued::Close { .. }))
        .map(|change| change.at().expect("the change holds its time"))
        .collect();
    assert_eq!(dated.len(), 3, "{queued:?}");
    assert!(
        dated.iter().all(|at| (before..=after).contains(at)),
        "{dated:?}"
    );
}

#[test]
fn a_lost_page_turn_or_status_keeps_its_mark_in_the_queue_with_a_time() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let place = ReadingPosition {
        chapter: "c.xhtml".into(),
        offset: 9,
    };
    let sent = Queued::Position {
        library: library(),
        book: BookId(1),
        position: place.clone(),
        at: None,
    };
    offline
        .queue_lost(&sent, "lost-mark", || {
            offline.queue_position(&library(), BookId(1), &place)
        })
        .unwrap();
    let read = Some(ReadingStatus::Read);
    let sent = Queued::Status {
        library: library(),
        book: BookId(1),
        status: read,
        at: None,
    };
    offline
        .queue_lost(&sent, "lost-status", || {
            offline.queue_status(&library(), BookId(1), read)
        })
        .unwrap();
    let marks = Mutex::new(Vec::new());
    offline
        .flush_with(&|change, mark, _| {
            if matches!(change, Queued::Position { .. } | Queued::Status { .. }) {
                marks.lock().unwrap().push(mark.to_owned());
            }
            Ok((None, ChangedNote::default()))
        })
        .unwrap();
    assert_eq!(*marks.lock().unwrap(), ["lost-mark", "lost-status"]);
}

#[test]
fn a_page_turn_after_a_lost_one_that_was_not_queued_has_its_own_mark() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let place = ReadingPosition {
        chapter: "c.xhtml".into(),
        offset: 9,
    };
    let lost = Queued::Position {
        library: library(),
        book: BookId(1),
        position: place.clone(),
        at: None,
    };
    offline
        .queue_lost(&lost, "lost-mark", || Err::<(), _>(down()))
        .unwrap_err();
    offline
        .queue_position(&library(), BookId(1), &place)
        .unwrap();
    offline
        .flush_with(&|_, mark, _| {
            assert_ne!(mark, "lost-mark", "the library skips a mark that it knows");
            Ok((None, ChangedNote::default()))
        })
        .unwrap();
}

fn kept_book(offline: &Offline) {
    use ryn_fixtures::books::{BookSpec, epub};
    let detail: BookDetail = serde_json::from_value(serde_json::json!({
        "row": row(1, "Emma", &["Jane Austen"], None),
        "identifiers": {}, "genres": [], "tags": [], "reads": [],
        "annotations": [], "files": [], "extra": {},
    }))
    .unwrap();
    let file = offline.root.join("emma.epub");
    fs::write(&file, epub(&BookSpec::new("Emma", "Jane Austen"))).unwrap();
    offline
        .keep_book(&library(), (&detail, 0), &file, false)
        .unwrap();
}

#[test]
fn the_open_page_of_a_kept_book_shows_the_note_that_the_library_merged() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    kept_book(&offline);
    offline.open_copy(&library(), BookId(1)).unwrap();
    let new = NewHighlight {
        chapter: 0,
        start: 0,
        end: 5,
        color: HighlightColor::Yellow,
        note: None,
    };
    let made = [(); 2].map(|()| {
        offline
            .queue_highlight(&library(), BookId(1), &new)
            .unwrap()
    });
    let change = HighlightChange::both(Some("Mine".into()), HighlightColor::Yellow);
    offline
        .queue_update(&library(), BookId(1), &made[0].id, &change)
        .unwrap();
    let merged = ChangedNote {
        before: Some("Theirs".into()),
        now: Some("Theirs\n\nMine".into()),
    };
    offline
        .flush_with(&|change, _, _| match change {
            Queued::Update { .. } => Ok((None, merged.clone())),
            _ => Ok((None, ChangedNote::default())),
        })
        .unwrap();

    let page = offline.reader_chapter(&library(), BookId(1), 0).unwrap();
    let note_of = |id: &str| {
        let highlight = page.highlights.iter().find(|h| h.id == id).unwrap();
        highlight.note.as_deref()
    };
    assert_eq!(note_of(&made[0].id), Some("Theirs\n\nMine"));
    assert_eq!(note_of(&made[1].id), None, "the other highlight");
}

#[test]
fn a_close_closes_the_reader_of_only_its_book() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    kept_book(&offline);
    offline.open_copy(&library(), BookId(1)).unwrap();
    assert!(!offline.close_reader(&library(), BookId(2)));
    assert!(!offline.close_reader(&LibraryId("other".into()), BookId(1)));
    assert!(offline.is_open(&library(), BookId(1)));
    assert!(offline.close_reader(&library(), BookId(1)));
    assert!(!offline.is_open(&library(), BookId(1)));
}

#[test]
fn a_read_without_a_reader_opens_no_copy_of_a_book_that_is_open_from_its_library() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    kept_book(&offline);
    let read = || offline.open_copy(&library(), BookId(1)).unwrap();
    let is_open = || offline.is_open(&library(), BookId(1));
    read();
    assert!(is_open(), "the next calls of the program read the copy");
    opened(&offline, None);
    assert!(!is_open());
    read();
    assert!(!is_open());
    offline.reader_closed(&library(), BookId(1));
    read();
    assert!(is_open());
}

#[test]
fn the_details_of_a_kept_book_show_a_queued_bookmark() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    kept_book(&offline);
    let bookmark: Bookmark = serde_json::from_value(serde_json::json!({
        "id": "b1", "position": { "chapter": "one", "offset": 5 },
        "title": null, "text": "Fear.", "created": 0,
    }))
    .unwrap();
    offline
        .queue_made_bookmark(&library(), BookId(1), &bookmark)
        .unwrap();
    let shown = offline.detail_with_queue(&library(), BookId(1)).unwrap();
    assert_eq!(shown.bookmarks, [bookmark]);
}

#[cfg(target_os = "linux")]
fn without_rights_to_delete<T: Send>(folder: &Path, call: impl FnOnce() -> T + Send) -> T {
    use std::os::unix::fs::PermissionsExt as _;
    let set_mode = |mode| fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
    set_mode(0o555);
    // The superuser deletes in each folder, so its thread takes the rights of the user "nobody".
    // SAFETY: setfsuid has no preconditions, and it changes only the calling thread.
    let nobody = || unsafe { libc::setfsuid(65_534) };
    let result = thread::scope(|scope| {
        let limited = scope.spawn(|| {
            nobody();
            call()
        });
        limited.join().unwrap()
    });
    set_mode(0o700);
    result
}

#[cfg(target_os = "linux")]
#[test]
fn a_kept_book_that_cannot_be_deleted_gives_the_fault_and_stays_in_the_list() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let book = offline.book_dir(&library(), BookId(1)).unwrap();
    offline.make_folder(&book).unwrap();
    fs::write(epub_file(&book, &[]), b"epub").unwrap();
    fs::write(book.join("detail.json"), br#"{"files": []}"#).unwrap();

    let forget = || offline.forget_book(&library(), BookId(1));
    let forgotten = without_rights_to_delete(&book, forget);

    assert_eq!(offline.books(&library()), [BookId(1)]);
    assert_eq!(forgotten.unwrap_err().message, Fault::NoAccess.message());
    forget().unwrap();
    assert!(offline.books(&library()).is_empty());
    forget().unwrap();
}

#[cfg(target_os = "linux")]
fn kept_with_a_highlight(offline: &Offline) -> (PathBuf, BookDetail) {
    use std::os::unix::fs::PermissionsExt as _;
    // The user "nobody" of `without_rights_to_delete` reads the files.
    fs::set_permissions(&offline.root, fs::Permissions::from_mode(0o755)).unwrap();
    let mut detail: BookDetail = serde_json::from_value(serde_json::json!({
        "row": row(1, "Emma", &["Jane Austen"], None),
        "identifiers": {}, "genres": [], "tags": [], "reads": [],
        "annotations": [], "files": [], "extra": {},
    }))
    .unwrap();
    highlight("h1").apply_to_highlights(&mut detail.annotations);
    let epub = offline.root.join("emma.epub");
    fs::write(&epub, b"epub").unwrap();
    let kept = (&detail, 0);
    offline.keep_book(&library(), kept, &epub, false).unwrap();
    (offline.book_dir(&library(), BookId(1)).unwrap(), detail)
}

#[cfg(target_os = "linux")]
fn after_a_new_start(dir: &Path) -> Offline {
    let app = offline(dir);
    app.remember_libraries(&[LibraryInfo {
        id: library(),
        name: "Library".into(),
        data_folder: PathBuf::new(),
    }]);
    app
}

/// As a read of the library: the details, then the reading place.
#[cfg(target_os = "linux")]
fn read_copy(offline: &Offline, detail: &BookDetail) {
    let seen = offline.changes_of(&library(), BookId(1));
    offline.remember_detail(&library(), (detail, seen));
    library_gives(offline, Some(&place(1)));
}

#[cfg(target_os = "linux")]
fn library_gives(offline: &Offline, place: Option<&ReadingPosition>) {
    let now = {
        let mut copies = offline.details.lock();
        let copy = offline.copy_state(&mut copies, &library(), BookId(1));
        copy.place_changes
    };
    offline.remember_server_position(&library(), BookId(1), (place, now));
}

#[cfg(target_os = "linux")]
fn place(offset: u32) -> ReadingPosition {
    ReadingPosition {
        chapter: "one".into(),
        offset,
    }
}

#[cfg(target_os = "linux")]
fn place_of_the_copy(offline: &Offline) -> Option<u32> {
    let place = offline.place(&library(), BookId(1));
    place.map(|place| place.offset)
}

#[cfg(target_os = "linux")]
#[test]
fn a_copy_that_took_no_reading_place_shows_the_newest_one_and_takes_it_later() {
    // A page turn that the library took, one that waits in the queue, the place of another reader,
    // and a finished book.
    for way in 0..4 {
        // A copy without a place gets its first one.
        for before in [None, Some(place(1))] {
            let dir = tempfile::tempdir().unwrap();
            let (folder, detail) = kept_with_a_highlight(&offline(dir.path()));
            let app = after_a_new_start(dir.path());
            app.remember_detail(&library(), (&detail, app.changes_of(&library(), BookId(1))));
            library_gives(&app, before.as_ref());
            assert_eq!(app.unsettled_copies(), []);
            let on_disk = || place_of_the_copy(&offline(dir.path()));
            let old = before.as_ref().map(|place| place.offset);
            // The user "nobody" of `without_rights_to_delete` writes the queue.
            let server = app.dir().unwrap();
            let all = std::os::unix::fs::PermissionsExt::from_mode(0o777);
            fs::set_permissions(server, all).unwrap();

            without_rights_to_delete(&folder, || {
                let (library, book) = (&library(), BookId(1));
                app.remember_position(library, book, &place(62));
                match way {
                    0 => app.remember_position(library, book, &place(63)),
                    1 => app.queue_position(library, book, &place(63)).unwrap(),
                    2 => library_gives(&app, Some(&place(63))),
                    _ => library_gives(&app, None),
                }
                app.write_unwritten();
            });
            let new = (way != 3).then_some(63);
            assert_eq!(on_disk(), old, "precondition: the write failed");
            assert_eq!(place_of_the_copy(&app), new, "{way}");
            // A finished book without a place in its copy has nothing to write.
            let is_unsettled = !app.unsettled_copies().is_empty();
            assert_eq!(is_unsettled, way != 3 || before.is_some(), "{way}");

            app.write_unwritten();
            assert_eq!(on_disk(), new, "{way}");
            assert!(app.unwritten.lock().is_empty());
            library_gives(&app, Some(&place(1)));
            // The page turn of the queue is newer.
            assert_eq!(on_disk(), Some(if way == 1 { 63 } else { 1 }));
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_removed_copy_takes_its_waiting_reading_place_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let app = offline(dir.path());
    let (folder, detail) = kept_with_a_highlight(&app);
    without_rights_to_delete(&folder, || {
        app.remember_position(&library(), BookId(1), &place(63));
    });
    app.forget_book(&library(), BookId(1)).unwrap();
    app.write_unwritten();
    assert!(!folder.exists());

    let seen = app.changes_of(&library(), BookId(1));
    let epub = dir.path().join("emma.epub");
    app.keep_book(&library(), (&detail, seen), &epub, false)
        .unwrap();
    assert_eq!(place_of_the_copy(&app), None);
}

#[cfg(target_os = "linux")]
#[test]
fn a_copy_needs_the_place_of_the_library_after_a_new_start_and_a_change_of_its_reading_values() {
    let dir = tempfile::tempdir().unwrap();
    let (_, mut detail) = kept_with_a_highlight(&offline(dir.path()));
    let app = after_a_new_start(dir.path());
    let needs_place = || app.needs_place(&library(), BookId(1));
    let read = |detail: &BookDetail| {
        app.remember_detail(&library(), (detail, app.changes_of(&library(), BookId(1))));
    };
    read(&detail);
    assert!(needs_place(), "another process can have failed to write it");
    app.queue_position(&library(), BookId(1), &place(2))
        .unwrap();
    assert!(needs_place(), "the library can have a newer one");
    app.remember_position(&library(), BookId(1), &place(3));
    assert!(!needs_place(), "the library took the page turn");
    let flushed = app.flush_with(&|_, _, _| Ok((None, ChangedNote::default())));
    flushed.unwrap();
    send_note(&offline(dir.path()), "of another process");
    read(&detail);
    assert!(needs_place(), "the other process can have failed too");
    read_copy(&app, &detail);
    read(&detail);
    assert!(!needs_place());

    let changes: [fn(&mut BookDetail); 4] = [
        |detail| detail.row.percent_read = Some(63.0),
        |detail| detail.row.last_read = Some(ryn_api::Timestamp::now()),
        |detail| detail.row.status = Some(ReadingStatus::CurrentlyReading),
        |detail| detail.time_spent_seconds = Some(60),
    ];
    for change in changes {
        change(&mut detail);
        read(&detail);
        assert!(needs_place());
        assert_eq!(app.unsettled_copies(), [(library(), BookId(1))]);
        read_copy(&app, &detail);
        assert!(!needs_place());
    }
    let mut comic = detail.clone();
    comic.row.formats = vec![ryn_api::Format::Cbz];
    comic.row.percent_read = Some(70.0);
    read(&comic);
    assert!(!needs_place(), "the copy of a comic holds no place");
    app.forget_book(&library(), BookId(1)).unwrap();
    read(&detail);
    assert!(!needs_place(), "a book without a copy has no place here");
}

#[cfg(target_os = "linux")]
fn settled_at_a_place(dir: &Path) -> (Offline, PathBuf, BookDetail) {
    let (folder, detail) = kept_with_a_highlight(&offline(dir));
    let app = after_a_new_start(dir);
    read_copy(&app, &detail);
    assert_eq!(app.unsettled_copies(), []);
    (app, folder, detail)
}

#[cfg(target_os = "linux")]
fn send_all(offline: &Offline) {
    let sent = offline.flush_with(&|_, _, _| Ok((None, ChangedNote::default())));
    sent.unwrap();
}

pub(super) fn opened(offline: &Offline, place: Option<(&ReadingPosition, PlaceChanges)>) {
    let reading = OpenReading {
        comic: false,
        private: false,
        chapter_lengths: Vec::new(),
    };
    offline.opened_on_server(&library(), BookId(1), reading, place);
}

#[cfg(target_os = "linux")]
#[test]
fn an_answer_that_is_older_than_a_page_turn_replaces_no_place_and_the_copy_is_read_again() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Turn {
        InTheLibrary,
        Waits,
        WaitedAndWent,
        NotOnTheDisk,
        OfAnotherProcess,
        OfAnotherProcessAndBack,
        OfAnotherProcessThatAskedAgain,
        OfAReaderThatOpened,
    }
    for turn in [
        Turn::InTheLibrary,
        Turn::Waits,
        Turn::WaitedAndWent,
        Turn::NotOnTheDisk,
        Turn::OfAnotherProcess,
        Turn::OfAnotherProcessAndBack,
        Turn::OfAnotherProcessThatAskedAgain,
        Turn::OfAReaderThatOpened,
    ] {
        // `None`: the library held the book as finished.
        for old in [None, Some(place(2))] {
            let dir = tempfile::tempdir().unwrap();
            let (app, folder, _) = settled_at_a_place(dir.path());
            let (library, book) = (&library(), BookId(1));
            let seen = app.place_changes_of(library, book).unwrap();
            let mut newest = Some(63);
            match turn {
                Turn::InTheLibrary => app.remember_position(library, book, &place(63)),
                Turn::Waits => app.queue_position(library, book, &place(63)).unwrap(),
                Turn::WaitedAndWent => {
                    app.queue_position(library, book, &place(63)).unwrap();
                    send_all(&app);
                }
                Turn::NotOnTheDisk => without_rights_to_delete(&folder, || {
                    app.remember_position(library, book, &place(63));
                }),
                Turn::OfAnotherProcess => {
                    offline(dir.path()).remember_position(library, book, &place(63));
                }
                Turn::OfAnotherProcessAndBack => {
                    let other = offline(dir.path());
                    other.remember_position(library, book, &place(63));
                    other.remember_position(library, book, &place(1));
                    newest = Some(1);
                }
                Turn::OfAnotherProcessThatAskedAgain => {
                    let other = offline(dir.path());
                    other.remember_position(library, book, &place(62));
                    library_gives(&other, Some(&place(63)));
                }
                Turn::OfAReaderThatOpened => {
                    opened(&app, None);
                    newest = Some(1);
                }
            }
            app.remember_server_position(library, book, (old.as_ref(), seen));
            assert_eq!(place_of_the_copy(&app), newest, "{turn:?}");

            app.reader_closed(library, book);
            app.write_unwritten();
            let copy = [(library.clone(), book)];
            assert_eq!(app.unsettled_copies(), copy, "{turn:?}");
            assert!(app.needs_place(library, book), "{turn:?}");
            send_all(&app);
            let seen = app.place_changes_of(library, book).unwrap();
            app.remember_server_position(library, book, (Some(&place(80)), seen));
            assert_eq!(place_of_the_copy(&app), Some(80), "{turn:?}");
            assert_eq!(app.unsettled_copies(), [], "{turn:?}");
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_page_turn_that_waits_at_the_question_makes_the_answer_old() {
    let dir = tempfile::tempdir().unwrap();
    let (app, ..) = settled_at_a_place(dir.path());
    let asks = || app.place_changes_of(&library(), BookId(1));
    app.queue_position(&library(), BookId(1), &place(63))
        .unwrap();
    assert_eq!(asks(), None, "the queue can go before the answer comes");
    send_all(&app);
    assert!(asks().is_some());
}

#[cfg(target_os = "linux")]
#[test]
fn a_question_during_a_page_turn_waits_until_the_turn_is_in_the_queue() {
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    let (app, ..) = settled_at_a_place(dir.path());
    thread::scope(|scope| {
        let queue = app.queue.lock();
        let turns = scope.spawn(|| app.queue_position(&library(), BookId(1), &place(63)));
        until_the_other_threads_wait();
        assert_eq!(place_of_the_copy(&app), Some(63), "the page turn");
        let holds_the_place = app.details.try_lock().is_none();
        drop(queue);
        turns.join().unwrap().unwrap();
        assert!(holds_the_place);
    });
}

/// In both orders, with the older and the newer place in each.
#[cfg(target_os = "linux")]
#[test]
fn two_answers_of_the_library_at_the_same_time_leave_the_place_of_the_open_or_of_the_last() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Read {
        /// The list, the check, the page of the book, the thread of the reader, and "available
        /// offline".
        Place,
        Open,
    }
    use Read::{Open, Place};
    for reads in [(Place, Place), (Place, Open), (Open, Place), (Open, Open)] {
        for places in [(2, 80), (80, 2), (2, 2)] {
            let dir = tempfile::tempdir().unwrap();
            let (app, ..) = settled_at_a_place(dir.path());
            let (library, book) = (&library(), BookId(1));
            let seen = app.place_changes_of(library, book).unwrap();
            for (read, offset) in [(reads.0, places.0), (reads.1, places.1)] {
                if read == Open {
                    opened(&app, Some((&place(offset), seen)));
                } else {
                    let place = place(offset);
                    app.remember_server_position(library, book, (Some(&place), seen));
                }
            }
            app.reader_closed(library, book);
            let case = format!("{reads:?} {places:?}");
            let is_last = reads != (Open, Place);
            let newest = if is_last { places.1 } else { places.0 };
            assert_eq!(place_of_the_copy(&app), Some(newest), "{case}");
            let is_settled = is_last && places.0 == places.1;
            assert_eq!(!app.needs_place(library, book), is_settled, "{case}");

            library_gives(&app, Some(&place(80)));
            assert_eq!(place_of_the_copy(&app), Some(80), "{case}");
            assert!(!app.needs_place(library, book), "{case}");
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn the_answers_of_two_processes_at_the_same_time_leave_the_last_place() {
    for (first, last) in [(2, 80), (80, 2)] {
        for app_is_last in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let (app, ..) = settled_at_a_place(dir.path());
            // The file has the ID of a page turn, and no answer must count as a new one.
            app.remember_position(&library(), BookId(1), &place(1));
            let other = offline(dir.path());
            let seen = |of: &Offline| of.place_changes_of(&library(), BookId(1)).unwrap();
            let (of_app, of_other) = ((&app, seen(&app)), (&other, seen(&other)));
            let order = if app_is_last {
                [of_other, of_app]
            } else {
                [of_app, of_other]
            };
            for ((process, seen), offset) in order.into_iter().zip([first, last]) {
                let answer = (Some(&place(offset)), seen);
                process.remember_server_position(&library(), BookId(1), answer);
            }
            let case = format!("{first}, {last}, the app is last: {app_is_last}");
            assert_eq!(place_of_the_copy(&app), Some(last), "{case}");
            assert!(app.needs_place(&library(), BookId(1)), "{case}");
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn an_older_answer_that_waits_for_the_open_of_a_book_does_not_replace_its_place() {
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    let (app, ..) = settled_at_a_place(dir.path());
    let seen = app.place_changes_of(&library(), BookId(1)).unwrap();
    thread::scope(|scope| {
        // The open stops at its first read of a file of the copy, when it holds the state.
        let files = app.unwritten.lock();
        scope.spawn(|| opened(&app, Some((&place(80), seen))));
        until_the_other_threads_wait();
        assert!(app.details.try_lock().is_none(), "the open");
        scope.spawn(|| {
            let answer = (Some(&place(2)), seen);
            app.remember_server_position(&library(), BookId(1), answer);
        });
        until_the_other_threads_wait();
        drop(files);
    });
    assert_eq!(place_of_the_copy(&app), Some(80));
}

#[cfg(target_os = "linux")]
#[test]
fn a_change_that_waits_for_the_removal_of_a_copy_does_not_make_its_folder_again() {
    ryn_test_rules::own_process!();
    let changes: [fn(&Offline, PlaceChanges); 2] = [
        |app, _| app.remember_position(&library(), BookId(1), &place(63)),
        |app, seen| {
            let answer = (Some(&place(63)), seen);
            app.remember_server_position(&library(), BookId(1), answer);
        },
    ];
    for change in changes {
        let dir = tempfile::tempdir().unwrap();
        let (app, folder, _) = settled_at_a_place(dir.path());
        let seen = app.place_changes_of(&library(), BookId(1)).unwrap();
        thread::scope(|scope| {
            let removal = app.details.lock();
            let changed = scope.spawn(|| change(&app, seen));
            until_the_other_threads_wait();
            fs::remove_dir_all(&folder).unwrap();
            drop(removal);
            changed.join().unwrap();
        });
        assert!(!folder.exists());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_book_that_the_user_keeps_while_its_reader_closes_stays() {
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    let (app, folder, _) = settled_at_a_place(dir.path());
    let marker = folder.join("for-reader");
    fs::write(&marker, b"").unwrap();
    opened(&app, None);
    thread::scope(|scope| {
        let keeps = app.details.lock();
        let closes = scope.spawn(|| app.reader_closed(&library(), BookId(1)));
        until_the_other_threads_wait();
        // Else the copy thread, after the removal, would make a copy that no close removes.
        assert!(!app.is_reading(&library(), BookId(1)));
        fs::remove_file(&marker).unwrap();
        drop(keeps);
        closes.join().unwrap();
    });
    assert_eq!(app.books(&library()), [BookId(1)]);
}

#[cfg(target_os = "linux")]
#[test]
fn a_book_that_the_user_keeps_during_the_removal_of_its_reader_copy_stays() {
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    let (app, folder, detail) = settled_at_a_place(dir.path());
    fs::write(folder.join("for-reader"), b"").unwrap();
    let epub = dir.path().join("emma.epub");
    thread::scope(|scope| {
        let removal = app.details.lock();
        let keeps = scope.spawn(|| app.keep_book(&library(), (&detail, 0), &epub, false));
        until_the_other_threads_wait();
        fs::remove_dir_all(&folder).unwrap();
        drop(removal);
        keeps.join().unwrap().unwrap();
    });
    assert_eq!(app.books(&library()), [BookId(1)]);
    assert_eq!(
        fs::read(epub_file(&folder, &detail.files)).unwrap(),
        b"epub"
    );
}

#[cfg(target_os = "linux")]
type Step<'a> = Box<dyn Fn() + 'a>;

#[cfg(target_os = "linux")]
fn interleavings(lists: &[Vec<usize>]) -> Vec<Vec<usize>> {
    if lists.iter().all(Vec::is_empty) {
        return vec![Vec::new()];
    }
    let mut all = Vec::new();
    for (at, list) in lists.iter().enumerate() {
        let Some((first, rest)) = list.split_first() else {
            continue;
        };
        let mut left = lists.to_vec();
        left[at] = rest.to_vec();
        for mut order in interleavings(&left) {
            order.insert(0, *first);
            all.push(order);
        }
    }
    all
}

/// Between the two steps of a keep, which copies the EPUB without a hold, each other step can come.
#[cfg(target_os = "linux")]
#[test]
fn a_book_that_the_user_keeps_stays_in_each_order_of_the_copy_thread_and_the_close() {
    use std::cell::RefCell;

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Before {
        NoCopy,
        CopyOfTheReader,
        OlderEpub,
        Kept,
    }
    const KEEP: [usize; 2] = [0, 1];
    const COPY_THREAD: [usize; 2] = [2, 3];
    const CLOSE: usize = 4;
    let lists = |user_keeps: bool| {
        let keep = if user_keeps { KEEP.to_vec() } else { vec![] };
        [keep, COPY_THREAD.to_vec(), vec![CLOSE]]
    };
    let (with_user, without_user) = (interleavings(&lists(true)), interleavings(&lists(false)));
    assert_eq!((with_user.len(), without_user.len()), (30, 3));

    for before in [
        Before::NoCopy,
        Before::CopyOfTheReader,
        Before::OlderEpub,
        Before::Kept,
    ] {
        for order in with_user.iter().chain(&without_user) {
            let case = format!("{before:?}, {order:?}");
            let dir = tempfile::tempdir().unwrap();
            let (app, folder, detail) = settled_at_a_place(dir.path());
            let epub = dir.path().join("emma.epub");
            opened(&app, None);
            match before {
                Before::Kept => {}
                Before::NoCopy => app.forget_book(&library(), BookId(1)).unwrap(),
                Before::CopyOfTheReader => fs::write(folder.join("for-reader"), b"").unwrap(),
                Before::OlderEpub => {
                    fs::write(folder.join("for-reader"), b"").unwrap();
                    let mut old = detail.clone();
                    old.files = serde_json::from_value(serde_json::json!([{
                        "format": "epub", "path": "emma.epub", "content_hash": "older",
                        "size": 4, "original_name": null,
                    }]))
                    .unwrap();
                    fs::write(folder.join("detail.json"), to_json(&old).unwrap()).unwrap();
                    fs::write(epub_file(&folder, &old.files), b"older").unwrap();
                }
            }

            let copies = [RefCell::new(None), RefCell::new(None)];
            let begin = |for_reader: bool| {
                let is_done = app
                    .keep_files(&library(), (&detail, 0), None, for_reader)
                    .unwrap();
                let copy = (!is_done).then(|| app.copy_epub(&library(), &epub).unwrap());
                *copies[usize::from(for_reader)].borrow_mut() = copy;
            };
            let end = |for_reader: bool| {
                let Some(copy) = copies[usize::from(for_reader)].take() else {
                    return;
                };
                let is_done = app.keep_files(&library(), (&detail, 0), Some(&copy), for_reader);
                assert!(is_done.unwrap(), "{case}");
            };
            let steps: [Step<'_>; 5] = [
                Box::new(|| begin(false)),
                Box::new(|| end(false)),
                Box::new(|| begin(true)),
                Box::new(|| end(true)),
                Box::new(|| app.reader_closed(&library(), BookId(1))),
            ];
            for step in order {
                steps[*step]();
            }

            if order.contains(&KEEP[0]) || before == Before::Kept {
                assert_eq!(app.books(&library()), [BookId(1)], "{case}");
                let kept = fs::read(epub_file(&folder, &detail.files)).unwrap();
                assert_eq!(kept, b"epub", "{case}");
                let details = app.copy_detail(&library(), BookId(1));
                assert_eq!(details.unwrap().files, detail.files, "{case}");
            } else {
                assert!(!folder.exists(), "{case}");
            }
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_choice_of_the_user_before_the_hold_of_the_copy_thread_stays() {
    ryn_test_rules::own_process!();
    for keeps in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let (app, folder, detail) = settled_at_a_place(dir.path());
        opened(&app, None);
        if keeps {
            fs::write(folder.join("for-reader"), b"").unwrap();
        }
        let new_epub = app
            .copy_epub(&library(), &dir.path().join("emma.epub"))
            .unwrap();
        thread::scope(|scope| {
            let user = app.details.lock();
            let copies =
                scope.spawn(|| app.keep_files(&library(), (&detail, 0), Some(&new_epub), true));
            until_the_other_threads_wait();
            if keeps {
                fs::remove_file(folder.join("for-reader")).unwrap();
            } else {
                fs::remove_dir_all(&folder).unwrap();
            }
            drop(user);
            assert!(copies.join().unwrap().unwrap());
        });
        let kept = !app.books(&library()).is_empty();
        assert_eq!(kept, keeps, "the user keeps the book: {keeps}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_switch_of_the_server_during_a_keep_leaves_the_copy_with_its_server() {
    ryn_test_rules::own_process!();
    for for_reader in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let (app, _, detail) = settled_at_a_place(dir.path());
        app.forget_book(&library(), BookId(1)).unwrap();
        opened(&app, None);
        let epub = dir.path().join("emma.epub");
        thread::scope(|scope| {
            let hold = app.details.lock();
            let keeps = scope.spawn(|| app.keep_book(&library(), (&detail, 0), &epub, for_reader));
            until_the_other_threads_wait();
            app.set_server(Some("other"));
            drop(hold);
            keeps.join().unwrap().unwrap();
        });
        assert!(!app.folder_of("other").exists(), "{for_reader}");
        app.set_server(Some("server"));
        assert_eq!(app.copies_of(&library()), [BookId(1)], "{for_reader}");
    }
}

#[test]
fn a_reader_copy_that_cannot_become_a_kept_book_gives_the_fault() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    kept_book(&offline);
    let detail = offline.detail(&library(), BookId(1)).unwrap();
    let epub = dir.path().join("emma.epub");
    let folder = offline.book_dir(&library(), BookId(1)).unwrap();
    let marker = folder.join("for-reader");
    fs::write(&marker, b"").unwrap();
    let keep = || offline.keep_book(&library(), (&detail, 0), &epub, false);

    let held = hold(&marker, u32::MAX);
    keep().unwrap_err();
    assert!(offline.books(&library()).is_empty());
    drop(held);
    keep().unwrap();
    assert_eq!(offline.books(&library()), [BookId(1)]);
}

/// The user can keep the book until the thread holds the state of the copy.
#[cfg(target_os = "linux")]
#[test]
fn the_copy_thread_of_the_reader_marks_no_copy_before_it_holds_the_state() {
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    let (app, folder, detail) = settled_at_a_place(dir.path());
    app.forget_book(&library(), BookId(1)).unwrap();
    opened(&app, None);
    let epub = dir.path().join("emma.epub");
    thread::scope(|scope| {
        let keeps = app.details.lock();
        let copies = scope.spawn(|| app.keep_book(&library(), (&detail, 0), &epub, true));
        until_the_other_threads_wait();
        let is_marked = folder.join("for-reader").exists();
        drop(keeps);
        copies.join().unwrap().unwrap();
        assert!(!is_marked);
    });
}

#[cfg(target_os = "linux")]
#[test]
fn a_third_answer_does_not_settle_a_copy_after_two_that_differ() {
    let dir = tempfile::tempdir().unwrap();
    let (app, ..) = settled_at_a_place(dir.path());
    let seen = app.place_changes_of(&library(), BookId(1)).unwrap();
    for offset in [80, 2, 2] {
        let answer = (Some(&place(offset)), seen);
        app.remember_server_position(&library(), BookId(1), answer);
    }
    assert!(app.needs_place(&library(), BookId(1)));
}

#[cfg(target_os = "linux")]
#[test]
fn an_answer_that_passes_the_write_of_a_waiting_place_goes_into_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let (app, folder, _) = settled_at_a_place(dir.path());
    without_rights_to_delete(&folder, || library_gives(&app, Some(&place(2))));
    let seen = app.place_changes_of(&library(), BookId(1)).unwrap();
    app.write_unwritten();
    app.remember_server_position(&library(), BookId(1), (Some(&place(80)), seen));
    assert_eq!(place_of_the_copy(&offline(dir.path())), Some(80));
    assert_eq!(app.unsettled_copies(), []);
}

#[cfg(target_os = "linux")]
#[test]
fn a_page_turn_that_only_the_queue_took_leaves_the_copy_unsettled() {
    for is_on_disk in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let (app, folder, _) = settled_at_a_place(dir.path());
        // The user "nobody" of `without_rights_to_delete` writes the queue.
        let all = std::os::unix::fs::PermissionsExt::from_mode(0o777);
        fs::set_permissions(app.dir().unwrap(), all).unwrap();
        let turns = || app.queue_position(&library(), BookId(1), &place(63));
        let turned = if is_on_disk {
            turns()
        } else {
            without_rights_to_delete(&folder, turns)
        };
        turned.unwrap();
        assert_eq!(app.unsettled_copies().is_empty(), is_on_disk);
        assert_eq!(place_of_the_copy(&app), Some(63));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_page_turn_makes_no_read_of_the_details_old() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _, mut detail) = settled_at_a_place(dir.path());
    let seen = app.changes_of(&library(), BookId(1));
    app.remember_position(&library(), BookId(1), &place(62));
    app.queue_position(&library(), BookId(1), &place(63))
        .unwrap();
    detail.annotations[0].note = Some("Of another computer".into());
    app.remember_detail(&library(), (&detail, seen));
    let note = note_of_the_copy(&app);
    assert_eq!(note.as_deref(), Some("Of another computer"));
    assert_eq!(app.unsettled_copies(), []);
}

#[cfg(target_os = "linux")]
#[test]
fn a_read_that_began_before_a_save_replaces_no_saved_value() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _, read) = settled_at_a_place(dir.path());
    let save = |saved| app.keep_saved(&library(), BookId(1), saved);
    let seen = app.changes_of(&library(), BookId(1));
    save(SavedField::Review(Some("Saved.".into())));
    save(SavedField::Rating(Some(16)));
    assert!(!app.needs_place(&library(), BookId(1)));
    app.remember_detail(&library(), (&read, seen));
    let copy = app.copy_detail(&library(), BookId(1)).unwrap();
    assert_eq!(copy.review.as_deref(), Some("Saved."));
    assert_eq!(copy.row.rating, Some(16));
    save(SavedField::PercentRead(63.0));
    assert!(app.needs_place(&library(), BookId(1)), "the progress moved");
}

#[cfg(target_os = "linux")]
#[test]
fn a_change_during_a_read_keeps_no_older_value_of_another_field() {
    let shelf = |name: &str| SavedField::Shelf(name.into(), true);
    let fields = [
        SavedField::Review(Some("New.".into())),
        SavedField::ReviewSpoilers(true),
        SavedField::Rating(Some(20)),
        SavedField::Status(Some(ReadingStatus::DidNotFinish)),
        SavedField::PercentRead(63.0),
        shelf("New"),
        shelf("Newer"),
    ];
    for during in fields.iter().map(Some).chain([None]) {
        let dir = tempfile::tempdir().unwrap();
        let (app, _, old) = settled_at_a_place(dir.path());
        for field in &fields {
            app.keep_saved(&library(), BookId(1), field.clone());
        }
        app.remember_detail(&library(), (&old, app.changes_of(&library(), BookId(1))));
        let seen = app.changes_of(&library(), BookId(1));
        let mut read = old.clone();
        let of_others = fields.iter().filter(|field| Some(*field) != during);
        of_others.for_each(|field| field.put_in(&mut read));
        let mut made = old.annotations[0].clone();
        made.id = "made-meanwhile".into();
        app.keep_sent_highlight(&library(), BookId(1), &made);
        if let Some(during) = during {
            app.keep_saved(&library(), BookId(1), during.clone());
        }
        app.remember_detail(&library(), (&read, seen));
        let copies = [
            app.copy_detail(&library(), BookId(1)),
            app.detail(&library(), BookId(1)),
        ];
        for copy in copies.map(Option::unwrap) {
            let mut wanted = copy.clone();
            fields.iter().for_each(|field| field.put_in(&mut wanted));
            assert_eq!(copy, wanted, "{during:?}");
            assert!(copy.annotations.contains(&made), "{during:?}");
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn an_open_book_reads_its_place_again_only_after_it_closes() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _, mut detail) = settled_at_a_place(dir.path());
    opened(&app, None);
    detail.row.percent_read = Some(63.0);
    let seen = app.changes_of(&library(), BookId(1));
    app.remember_detail(&library(), (&detail, seen));
    assert!(!app.needs_place(&library(), BookId(1)));
    assert_eq!(app.unsettled_copies(), []);
    app.reader_closed(&library(), BookId(1));
    assert!(app.needs_place(&library(), BookId(1)));
    assert_eq!(app.unsettled_copies(), [(library(), BookId(1))]);
}

#[cfg(target_os = "linux")]
#[test]
fn the_place_of_the_open_goes_only_into_a_copy_without_a_place() {
    let dir = tempfile::tempdir().unwrap();
    let app = after_a_new_start(dir.path());
    let first = |offset| app.remember_first_position(&library(), BookId(1), &place(offset));
    first(1);
    let folder = app.book_dir(&library(), BookId(1)).unwrap();
    assert!(!folder.exists(), "the copy went when the book closed");
    let (_, detail) = kept_with_a_highlight(&app);
    let seen = app.changes_of(&library(), BookId(1));
    app.remember_detail(&library(), (&detail, seen));
    let seen = app.place_changes_of(&library(), BookId(1)).unwrap();
    first(1);
    first(2);
    assert_eq!(place_of_the_copy(&app), Some(1));
    assert!(app.needs_place(&library(), BookId(1)));
    app.remember_server_position(&library(), BookId(1), (Some(&place(3)), seen));
    assert!(app.needs_place(&library(), BookId(1)));
}

#[cfg(target_os = "linux")]
fn send_note(offline: &Offline, text: &str) {
    let note = Some(text.to_owned());
    let change = Queued::Update {
        library: library(),
        book: BookId(1),
        id: "h1".into(),
        change: HighlightChange::note(note.clone()),
    };
    let now = ChangedNote {
        before: None,
        now: note,
    };
    offline.keep_sent(&change, &now);
}

#[cfg(target_os = "linux")]
fn note_of_the_copy(offline: &Offline) -> Option<String> {
    let copy = offline.copy_detail(&library(), BookId(1)).unwrap();
    copy.into_highlight("h1").unwrap().note
}

#[cfg(target_os = "linux")]
#[test]
fn a_copy_that_took_no_write_shows_each_sent_note_and_takes_them_later() {
    let dir = tempfile::tempdir().unwrap();
    let app = offline(dir.path());
    let (folder, detail) = kept_with_a_highlight(&app);
    let on_disk = || note_of_the_copy(&offline(dir.path()));

    without_rights_to_delete(&folder, || {
        send_note(&app, "one");
        send_note(&app, "one two");
        app.write_unwritten();
        assert_eq!(note_of_the_copy(&app).as_deref(), Some("one two"));
    });
    assert_eq!(on_disk(), None, "precondition: the write failed");
    app.write_unwritten();
    assert_eq!(on_disk().as_deref(), Some("one two"));
    assert!(app.unwritten.lock().is_empty());

    let mut of_the_library = detail;
    of_the_library.annotations[0].note = Some("Of the library".into());
    without_rights_to_delete(&folder, || {
        let seen = app.changes_of(&library(), BookId(1));
        app.remember_detail(&library(), (&of_the_library, seen));
        assert_eq!(note_of_the_copy(&app).as_deref(), Some("Of the library"));
    });
    send_note(&app, "three");
    assert_eq!(on_disk().as_deref(), Some("three"));
}

#[cfg(target_os = "linux")]
#[test]
fn a_change_that_a_copy_did_not_take_replaces_no_later_write_of_another_process() {
    let dir = tempfile::tempdir().unwrap();
    let app = offline(dir.path());
    let (folder, _) = kept_with_a_highlight(&app);
    without_rights_to_delete(&folder, || send_note(&app, "one"));

    let other = offline(dir.path());
    send_note(&other, "of the other process");
    for _ in 0..2 {
        let shown = note_of_the_copy(&app);
        assert_eq!(shown.as_deref(), Some("of the other process"));
        app.write_unwritten();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_change_that_a_removed_copy_did_not_take_does_not_make_the_copy_again() {
    let dir = tempfile::tempdir().unwrap();
    let app = offline(dir.path());
    let (folder, _) = kept_with_a_highlight(&app);
    without_rights_to_delete(&folder, || send_note(&app, "one"));

    app.forget_book(&library(), BookId(1)).unwrap();
    app.write_unwritten();
    assert!(!folder.exists());
    assert!(app.unwritten.lock().is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn a_copy_is_unsettled_until_this_process_reads_it_and_after_a_failed_write() {
    let dir = tempfile::tempdir().unwrap();
    let (folder, detail) = kept_with_a_highlight(&offline(dir.path()));
    let app = after_a_new_start(dir.path());
    let copy = (library(), BookId(1));
    let unsettled = [copy.clone()];
    let read_again = || read_copy(&app, &detail);

    assert_eq!(app.unsettled_copies(), unsettled);
    read_again();
    assert_eq!(app.unsettled_copies(), []);
    send_note(&app, "one");
    assert_eq!(app.unsettled_copies(), []);
    without_rights_to_delete(&folder, || send_note(&app, "one two"));
    assert_eq!(app.unsettled_copies(), unsettled);
    read_again();
    assert_eq!(app.unsettled_copies(), []);
    send_note(&app, "three");
    without_rights_to_delete(&folder, read_again);
    assert_eq!(app.unsettled_copies(), unsettled);
    read_again();
    assert_eq!(app.unsettled_copies(), []);
}

#[cfg(target_os = "linux")]
#[test]
fn a_copy_that_changed_during_the_read_of_its_details_is_read_again() {
    for is_kept_again in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let (_, mut detail) = kept_with_a_highlight(&offline(dir.path()));
        let app = after_a_new_start(dir.path());
        detail.annotations[0].note = Some("Of the library".into());
        let epub = dir.path().join("emma.epub");
        let take = |seen| {
            if is_kept_again {
                let read = (&detail, seen);
                app.keep_book(&library(), read, &epub, false).unwrap();
            } else {
                app.remember_detail(&library(), (&detail, seen));
            }
            library_gives(&app, None);
        };

        let seen = app.changes_of(&library(), BookId(1));
        let mut other = detail.annotations[0].clone();
        other.id = "h2".into();
        app.keep_sent_highlight(&library(), BookId(1), &other);
        take(seen);
        assert_eq!(note_of_the_copy(&app), None);
        let unsettled = app.unsettled_copies();
        assert_eq!(unsettled, [(library(), BookId(1))], "{is_kept_again}");

        take(app.changes_of(&library(), BookId(1)));
        assert_eq!(note_of_the_copy(&app).as_deref(), Some("Of the library"));
        assert_eq!(app.unsettled_copies(), [], "{is_kept_again}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_copy_with_an_older_epub_takes_the_notes_and_keeps_their_places() {
    let dir = tempfile::tempdir().unwrap();
    let before = offline(dir.path());
    let (folder, mut old) = kept_with_a_highlight(&before);
    let bookmark = |id: &str, offset: u32| -> ryn_api::Bookmark {
        serde_json::from_value(serde_json::json!({
            "id": id, "position": { "chapter": "one", "offset": offset },
            "title": null, "text": "Fear.", "created": 0,
        }))
        .unwrap()
    };
    let with_epub = |detail: &mut BookDetail, hash: &str| {
        detail.files = serde_json::from_value(serde_json::json!([{
            "format": "epub", "path": "emma.epub", "content_hash": hash, "size": 4,
            "original_name": null,
        }]))
        .unwrap();
    };
    let mut gone = old.annotations[0].clone();
    gone.id = "gone".into();
    old.annotations.push(gone);
    old.bookmarks = vec![bookmark("b1", 5), bookmark("gone", 6)];
    with_epub(&mut old, "older");
    let seen = before.changes_of(&library(), BookId(1));
    let epub = dir.path().join("emma.epub");
    let kept = (&old, seen);
    before.keep_book(&library(), kept, &epub, false).unwrap();

    let mut new = old.clone();
    with_epub(&mut new, "newer");
    let moved = &mut new.annotations[0];
    moved.note = Some("Of the library".into());
    moved.color = HighlightColor::Blue;
    moved.chapter_index = Some(7);
    new.annotations[1].id = "h2".into();
    new.bookmarks = vec![bookmark("b1", 900), bookmark("b2", 901)];
    let app = after_a_new_start(dir.path());
    read_copy(&app, &new);

    let copy = offline(dir.path());
    let copy = copy.copy_detail(&library(), BookId(1)).unwrap();
    let ids: Vec<_> = copy.annotations.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["h1", "h2"]);
    let h1 = &copy.annotations[0];
    assert_eq!(h1.note.as_deref(), Some("Of the library"));
    assert_eq!(h1.color, HighlightColor::Blue);
    assert_eq!(h1.chapter_index, Some(0), "the place in the older EPUB");
    assert_eq!(copy.bookmarks, [bookmark("b1", 5), bookmark("b2", 901)]);
    assert_eq!(copy.files, old.files, "the next keep replaces the EPUB");
    assert_eq!(app.unsettled_copies(), []);

    // Nobody can say what a file that does not read holds.
    fs::write(folder.join("detail.json"), b"no details").unwrap();
    read_copy(&app, &new);
    assert!(!app.details.lock()[&(library(), BookId(1))].has_details);
    assert_eq!(app.books(&library()), []);
    let kept = (&new, app.changes_of(&library(), BookId(1)));
    app.keep_book(&library(), kept, &epub, false).unwrap();
    assert_eq!(app.books(&library()), [BookId(1)]);
}

#[cfg(target_os = "linux")]
#[test]
fn a_copy_that_another_process_changed_is_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let (_, detail) = kept_with_a_highlight(&offline(dir.path()));
    let app = after_a_new_start(dir.path());
    let unsettled = [(library(), BookId(1))];
    let seen = app.changes_of(&library(), BookId(1));
    send_note(&offline(dir.path()), "of the other process");
    app.remember_detail(&library(), (&detail, seen));
    let note = note_of_the_copy(&app);
    assert_eq!(note.as_deref(), Some("of the other process"));
    assert_eq!(app.unsettled_copies(), unsettled);

    read_copy(&app, &detail);
    assert_eq!(app.unsettled_copies(), []);
    send_note(&offline(dir.path()), "a later one of it");
    assert_eq!(app.unsettled_copies(), unsettled);
}

#[cfg(target_os = "linux")]
#[test]
fn a_copy_is_read_again_after_each_sign_that_its_details_are_old() {
    let dir = tempfile::tempdir().unwrap();
    let (_, detail) = kept_with_a_highlight(&offline(dir.path()));
    let app = after_a_new_start(dir.path());
    let seen = || app.changes_of(&library(), BookId(1));
    let settle = || {
        read_copy(&app, &detail);
        assert_eq!(app.unsettled_copies(), []);
    };
    let is_unsettled = || app.unsettled_copies() == [(library(), BookId(1))];
    let shown = |id: &str, note: Option<&str>| PlacedHighlight {
        id: id.into(),
        start: 0,
        end: 5,
        color: HighlightColor::Yellow,
        note: note.map(str::to_owned),
    };
    let remember_page = |shown: PlacedHighlight, seen| {
        app.remember_notes(&library(), BookId(1), (&[shown], seen));
    };

    settle();
    remember_page(shown("h1", None), seen());
    assert!(!is_unsettled(), "the page shows what the copy has");
    let old = seen();
    send_note(&app, "one");
    remember_page(shown("h1", Some("newer than the copy")), old);
    assert!(is_unsettled(), "the copy did not take the note of the page");

    settle();
    remember_page(shown("of-another-computer", None), seen());
    assert!(is_unsettled(), "the copy does not have the highlight");

    settle();
    app.set_server(Some("other"));
    kept_with_a_highlight(&app);
    app.set_server(Some("server"));
    assert!(is_unsettled(), "the copy of another server was settled");

    settle();
    let mut for_guest = detail.clone();
    for_guest.annotations.clear();
    for_guest.guest_sees = Some(ryn_api::GuestSees::ALL);
    app.remember_detail(&library(), (&for_guest, seen()));
    assert!(is_unsettled(), "a guest gets no notes");
    let epub = dir.path().join("emma.epub");
    let read = (&for_guest, seen());
    app.keep_book(&library(), read, &epub, false).unwrap();
    assert!(is_unsettled(), "a guest keeps the book again");
    assert_eq!(note_of_the_copy(&app).as_deref(), None);
}

#[test]
fn the_count_of_the_waiting_changes_goes_down_with_each_sent_change() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let changes = ["ash", "birch", "cedar", "elm", "fir"].map(word);
    offline.push_all(&changes).unwrap();
    let waiting = Mutex::new(Vec::new());

    offline
        .flush_with(&|_, _, _| {
            waiting.lock().unwrap().push(offline.pending().total());
            Ok((None, ChangedNote::default()))
        })
        .unwrap();

    assert_eq!(*waiting.lock().unwrap(), [5, 4, 3, 2, 1]);
    assert_eq!(offline.pending().total(), 0);
}

#[test]
fn a_kept_book_waits_for_another_program_that_holds_its_files() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let detail: BookDetail = serde_json::from_value(serde_json::json!({
        "row": row(1, "Emma", &["Jane Austen"], None),
        "identifiers": {}, "genres": [], "tags": [], "reads": [], "annotations": [],
        "files": [], "extra": {},
    }))
    .unwrap();
    let file = dir.path().join("Emma.epub");
    fs::write(&file, b"epub").unwrap();
    let book = offline.book_dir(&library(), BookId(1)).unwrap();

    opened(&offline, None);
    let copy = hold(&epub_file(&book, &detail.files), 2);
    offline
        .keep_book(&library(), (&detail, 0), &file, true)
        .unwrap();
    assert!(copy.has_ended(), "the copy got only one try");
    assert_eq!(fs::read(epub_file(&book, &detail.files)).unwrap(), b"epub");
    assert!(offline.books(&library()).is_empty());

    let marker = hold(&book.join("for-reader"), 2);
    offline
        .keep_book(&library(), (&detail, 0), &file, false)
        .unwrap();
    assert!(marker.has_ended(), "the marker got only one try");
    assert_eq!(offline.books(&library()), [BookId(1)]);
}

#[test]
fn a_flush_waits_for_another_program_that_holds_the_queue() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    offline.push(&word("harbour")).unwrap();
    let held = hold(&offline.queue_file().unwrap(), 2);
    offline
        .flush_with(&|_, _, _| Ok((None, ChangedNote::default())))
        .unwrap();
    assert!(held.has_ended(), "the empty queue got only one try");
    assert!(offline.queued().is_empty());
}
