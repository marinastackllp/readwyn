use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;
use ryn_api::HighlightColor;

fn offline(dir: &Path) -> Offline {
    let offline = Offline::new(dir.to_owned());
    offline.set_server(Some("server"));
    offline
}

fn library() -> LibraryId {
    LibraryId("library".into())
}

fn word(term: &str) -> Queued {
    Queued::Word {
        term: term.into(),
        library: library(),
        book: BookId(1),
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

fn row(id: u64, title: &str, authors: &[&str], series: Option<&str>) -> BookRow {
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
    // A final sigma in the query finds the medial sigma of the title, and the
    // other way round.
    assert_eq!(found("ὀδυσσεύσ"), [1]);
    assert_eq!(found("ὈΔΥΣΣΕΎΣ"), [1]);
    assert_eq!(found("Ὅμηρος"), [1]);
    // The series is part of the search text.
    assert_eq!(found("chronicles"), [2]);
    assert_eq!(found("  emma "), [3]);
    // Accents do not count, as in the library search.
    assert_eq!(found("bronte"), [4]);
    assert_eq!(found("BRONTË"), [4]);
    // Each word must match, in any order, and each can match in another field.
    assert_eq!(found("herbert dune"), [2]);
    assert_eq!(found("chronicles FRANK"), [2]);
    assert!(found("herbert emma").is_empty());
    assert_eq!(found("   ").len(), 4);
}

#[test]
fn a_flush_of_2000_changes_rewrites_the_queue_a_few_times() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    // An evening of offline reading: a position for each page turn.
    let changes: Vec<Queued> = (0..2000)
        .map(|i| Queued::Position {
            library: library(),
            book: BookId(1),
            position: ReadingPosition {
                chapter: "c.xhtml".into(),
                offset: i,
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
            Ok(None)
        })
        .unwrap();
    assert_eq!(sent.load(Ordering::SeqCst), 2000);
    assert!(offline.queued().is_empty());
    let rewrites = offline.writes.queue.load(Ordering::SeqCst);
    assert!(rewrites <= 2000 / BATCH + 2, "{rewrites} rewrites");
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
    // The app stops while the third change is on the way.
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        offline.flush_with(&|change, _, _| {
            if matches!(change, Queued::Position { .. }) {
                panic!("the app stops");
            }
            Ok(None)
        })
    }));
    assert!(stopped.is_err());
    drop(offline);

    // The app opens again.
    let offline = super::tests::offline(dir.path());
    let sent = Mutex::new(Vec::new());
    offline
        .flush_with(&|change, _, _| {
            sent.lock().unwrap().push(change.clone());
            Ok(None)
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
    // The app stopped after the server made the highlight and its ID was kept, but
    // before the change left the queue.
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
            Ok(None)
        })
        .unwrap();
    assert_eq!(sent.into_inner().unwrap(), ["server-1"]);
}

#[test]
fn a_status_of_many_books_writes_the_list_once() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let rows: Vec<BookRow> = (1..=500)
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
    assert_eq!(offline.queued().len(), 500);
    assert_eq!(offline.pending().books, 500);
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
                    // The user saves a word while the first change is on the way.
                    offline.push(&word("second")).unwrap();
                }
                sent.lock().unwrap().push(term.clone());
            }
            Ok(None)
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
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    offline.push(&highlight("local-1")).unwrap();
    let count = AtomicUsize::new(0);
    let (entered, first_entered) = mpsc::channel();
    let (go, wait) = mpsc::channel::<()>();
    let wait = Mutex::new(wait);
    let send = |_: &Queued, _: &str, _: &dyn Fn(&str) -> String| -> ApiResult<Option<String>> {
        let n = count.fetch_add(1, Ordering::SeqCst);
        if n == 0 {
            entered.send(()).unwrap();
            wait.lock().unwrap().recv().unwrap();
        }
        Ok(Some(format!("server-{n}")))
    };
    thread::scope(|s| {
        let first = s.spawn(|| offline.flush_with(&send));
        first_entered.recv().unwrap();
        // The library window and Settings both check the connection.
        let second = s.spawn(|| offline.flush_with(&send));
        thread::sleep(Duration::from_millis(200));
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
    // The highlight reaches the server, then the network goes.
    let error = offline
        .flush_with(&|change, _, _| match change {
            Queued::Highlight { .. } => Ok(Some("server-1".into())),
            _ => Err(down()),
        })
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Network);

    // The app quits and opens again; then the server can be reached.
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
            Ok(None)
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

/// The name of a temporary file of `name` that a process left that no longer runs.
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
    // A file of this process stays: it may write it now.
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
fn a_change_does_not_make_the_app_folder_again() {
    let dir = tempfile::tempdir().unwrap();
    // The app folder is gone: a disk that left, or a folder that the user moved.
    let app_folder = dir.path().join("readwyn");
    let offline = Offline::new(app_folder.join("Offline"));
    offline.set_server(Some("server"));

    let error = offline
        .queue_word("harbour", &library(), BookId(1))
        .unwrap_err();

    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(!app_folder.exists());
}

#[test]
fn a_change_of_a_highlight_in_the_queue_keeps_only_its_fields() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let file = offline.queue_file().unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    // A line of a change of the note and the colour.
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

/// A queued page turn, a queued progress, and a queued status hold the time of the change,
/// so the server keeps a newer place. A line of a newer version with a field that this
/// version does not know still reads.
#[test]
fn a_queued_page_turn_holds_its_time_and_a_line_of_a_newer_version_reads() {
    let dir = tempfile::tempdir().unwrap();
    let offline = offline(dir.path());
    let file = offline.queue_file().unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        &file,
        concat!(
            r#"{"kind":"progress","library":"library","book":1,"percent":40.0,"#,
            r#""at":1800000000000,"from_a_newer_version":true,"n":"1"}"#,
            "\n"
        ),
    )
    .unwrap();
    let before = ryn_api::Timestamp::now();
    let place = ReadingPosition {
        chapter: "c.xhtml".into(),
        offset: 9,
    };
    offline
        .queue_position(&library(), BookId(1), &place)
        .unwrap();
    offline.queue_progress(&library(), BookId(1), 50.0).unwrap();
    offline
        .queue_status(&library(), BookId(1), Some(ReadingStatus::Read))
        .unwrap();
    let after = ryn_api::Timestamp::now();
    let queued = offline.read_queued().unwrap();
    assert_eq!(queued[0].at(), Some(ryn_api::Timestamp(1_800_000_000_000)));
    let dated: Vec<_> = queued
        .iter()
        .filter(|change| {
            matches!(change, Queued::Position { position, .. } if *position == place)
                || matches!(change, Queued::Progress { percent, .. } if *percent == 50.0)
                || matches!(change, Queued::Status { .. })
        })
        .map(|change| change.at().expect("the change holds its time"))
        .collect();
    assert_eq!(dated.len(), 3, "{queued:?}");
    assert!(
        dated.iter().all(|at| (before..=after).contains(at)),
        "{dated:?}"
    );
}

/// A page turn or a status that the client sent online without a time and whose answer was
/// lost joins the queue with the mark of the send, also with the time that the queue gives
/// it: the server does not apply it twice.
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
            Ok(None)
        })
        .unwrap();
    assert_eq!(*marks.lock().unwrap(), ["lost-mark", "lost-status"]);
}
