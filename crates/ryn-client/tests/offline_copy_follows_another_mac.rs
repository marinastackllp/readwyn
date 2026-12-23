//! A book "Available offline" that the reader read further on the other Mac after the
//! keep: a page turn offline on the copy must not move the progress of the other Mac back
//! to the place of the day of the keep. A page turn offline goes on from the place
//! where the reading stopped on any Mac.
//!
//! Two Macs in one process, as in `tests/two_macs.rs` and
//! `tests/offline_copy_opens_at_the_last_position.rs`: Mac A holds the library, and Mac B
//! pairs with it over TCP on 127.0.0.1.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, Level, LibraryId, LinkState, ReadingPosition};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    server: Arc<Server>,
    client: Client,
}

fn core(paths: &Paths) -> Arc<Core> {
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    )
}

impl Mac {
    fn new(name: &str) -> Mac {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        ServerConfig {
            enabled: true,
            port: 0,
            ..ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
        let core = core(&paths);
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(
            core.clone(),
            StepClock::at(1_800_000_000_000, 1000),
            lock,
            name.to_owned(),
        )
        .unwrap();
        server.start().unwrap();
        let client = Client::new(
            core.clone(),
            Host::InProcess(server.clone()),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: name.to_owned(),
            },
            Arc::new(MemorySecrets::default()),
            Arc::new(NoAgent),
        );
        Mac {
            _dir: dir,
            paths,
            server,
            client,
        }
    }

    fn address(&self) -> String {
        self.server.tcp_address().unwrap().to_string()
    }

    fn library_with_books(&self) -> (LibraryId, BookId) {
        let root: PathBuf = self.paths.home.join("Calibre Library");
        ryn_fixtures::calibre::write_standard_library(&root);
        let library = self.client.import_calibre(None).unwrap().library.id;
        let book = self
            .client
            .list_books(&library, &BookQuery::default())
            .unwrap()
            .into_iter()
            .find(|r| r.readable)
            .expect("the standard library has a readable book")
            .id;
        (library, book)
    }

    fn pair_with(&self, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        self.client.connect_to(&other.address()).unwrap();
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }
}

/// Mac A runs again on the port of `address`, after `a.server.release()`.
fn restart(a: &Mac, address: &str) -> Arc<Server> {
    let lock = LibraryLock::try_take(&a.paths.app_support)
        .unwrap()
        .unwrap();
    let port = address.rsplit_once(':').unwrap().1.parse().unwrap();
    ServerConfig {
        enabled: true,
        port,
        ..ServerConfig::default()
    }
    .save(&a.paths.app_support)
    .unwrap();
    let again = Server::with_lock(
        a.server.core().clone(),
        StepClock::at(1_900_000_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    again.start().unwrap();
    again
}

fn percent(server: &Server, library: &LibraryId, book: BookId) -> Option<f32> {
    server.core().book(library, book).unwrap().row.percent_read
}

/// The scenario of a kept book that the reader reads on the iMac after the keep: `look`
/// is how the MacBook sees the library of the iMac before the iMac goes away.
fn page_turn_offline_after(look: impl Fn(&Mac, &LibraryId, BookId, Option<f32>)) {
    let a = Mac::new("Sid's iMac");
    let b = Mac::new("Sid's MacBook");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);

    // On the iMac, the reader starts the book: a page of the first chapter.
    let reader = a.client.open_reader(&library, book).unwrap();
    assert!(reader.chapters.len() >= 2, "the book has two chapters");
    let early = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 1,
    };
    let far = ReadingPosition {
        chapter: reader.chapters.last().unwrap().clone(),
        offset: 1,
    };
    a.client
        .set_reading_position(&library, book, &early)
        .unwrap();
    a.client.close_reader(&library, book).unwrap();

    // On the MacBook, the reader makes the book "Available offline" for a trip next week.
    // The copy takes the position that the server stores now: `early`.
    b.client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();

    // During the week, the reader reads the book far on the iMac.
    a.client.open_reader(&library, book).unwrap();
    a.client.set_reading_position(&library, book, &far).unwrap();
    a.client.close_reader(&library, book).unwrap();
    let before = percent(&a.server, &library, book);
    assert!(
        before.is_some_and(|p| p > 0.0),
        "the iMac stored progress: {before:?}"
    );
    // The MacBook still reaches the iMac.
    look(&b, &library, book, before);

    // On the trip, the iMac cannot be reached. The MacBook opens the kept book and turns
    // one page from where the copy opens, as the reader of `ryn-view` does.
    let address = a.address();
    a.server.release();
    let copy = b.client.open_reader(&library, book).unwrap();
    let opened = copy.position.clone();
    let turned = match &copy.position {
        Some(p) => ReadingPosition {
            chapter: p.chapter.clone(),
            offset: p.offset + 1,
        },
        None => ReadingPosition {
            chapter: copy.chapters[0].clone(),
            offset: 1,
        },
    };
    b.client
        .set_reading_position(&library, book, &turned)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();

    // Back home, the iMac is back: the queue goes there.
    let again = restart(&a, &address);
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    let after = percent(&again, &library, book);
    assert!(
        after.unwrap_or(0.0) >= before.unwrap_or(0.0),
        "the kept copy opened at {opened:?}, the position of the day of \"Available \
         offline\", not where the reading stopped on the iMac since ({far:?}); one page \
         turn offline moved the progress stored on the iMac from {before:?} back to {after:?}"
    );
}

#[test]
fn a_kept_copy_opens_where_the_other_mac_stopped() {
    page_turn_offline_after(|b, library, book, before| {
        // Its book screen shows the new progress.
        let shown = b.client.book(library, book).unwrap().row.percent_read;
        assert_eq!(shown, before, "the MacBook shows the progress of the iMac");
    });
}

#[test]
fn a_kept_copy_follows_the_other_mac_also_from_the_list() {
    page_turn_offline_after(|b, library, book, before| {
        // Only the list shows: the row of the book has the new progress.
        let rows = b.client.list_books(library, &BookQuery::default()).unwrap();
        let shown = rows.iter().find(|r| r.id == book).unwrap().percent_read;
        assert_eq!(shown, before, "the MacBook shows the progress of the iMac");
    });
}

/// A note that the reader wrote on the iMac after the keep shows in the kept copy: an edit
/// of the note offline starts from it, not from the note of the day of the keep.
#[test]
fn a_kept_copy_shows_a_note_written_on_the_other_mac_after_the_keep() {
    let a = Mac::new("Sid's iMac");
    let b = Mac::new("Sid's MacBook");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let (chapter, made) = (0..64)
        .find_map(|chapter| {
            a.client
                .create_highlight(
                    &library,
                    book,
                    &ryn_api::NewHighlight {
                        chapter,
                        start: 0,
                        end: 20,
                        color: ryn_api::HighlightColor::Yellow,
                        note: Some("First thoughts.".into()),
                    },
                )
                .ok()
                .map(|made| (chapter, made))
        })
        .expect("a chapter with text");
    b.client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();

    // On the iMac, the reader rewrites the note. The MacBook still reaches the iMac and
    // shows the book.
    a.client
        .update_highlight(
            &library,
            book,
            &made.id,
            &ryn_api::HighlightChange::note(Some("Second thoughts.".into())),
        )
        .unwrap();
    b.client.book(&library, book).unwrap();

    // On the trip, the copy opens: its highlight has the note of the iMac.
    a.server.release();
    b.client.open_reader(&library, book).unwrap();
    let note = b
        .client
        .book(&library, book)
        .unwrap()
        .annotations
        .into_iter()
        .find(|h| h.id == made.id)
        .and_then(|h| h.note);
    let copy = b.client.reader_chapter(&library, book, chapter);
    b.client.close_reader(&library, book).unwrap();
    assert_eq!(note.as_deref(), Some("Second thoughts."));
    let in_copy = copy
        .unwrap()
        .highlights
        .into_iter()
        .find(|h| h.id == made.id)
        .and_then(|h| h.note);
    assert_eq!(
        in_copy.as_deref(),
        Some("Second thoughts."),
        "the copy kept the note of the day of the keep"
    );
}

/// "Read again" opens a finished book at its start, also from the kept copy. The place of the
/// new read then counts.
#[test]
fn a_kept_copy_of_a_finished_book_opens_at_its_start() {
    let a = Mac::new("Sid's iMac");
    let b = Mac::new("Sid's MacBook");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    let reader = b.client.open_reader(&library, book).unwrap();
    let place = |chapter: &String| ReadingPosition {
        chapter: chapter.clone(),
        offset: 1,
    };
    let last = place(reader.chapters.last().unwrap());
    b.client
        .set_reading_position(&library, book, &last)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();
    b.client.record_progress(&library, book, 100.0).unwrap();
    let detail = b.client.book(&library, book).unwrap();
    assert_eq!(detail.row.percent_read, Some(100.0));

    a.server.release();

    let copy = b.client.open_reader(&library, book).unwrap();
    assert_eq!(copy.position, None);
    let first = place(&copy.chapters[0]);
    b.client
        .set_reading_position(&library, book, &first)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();
    let copy = b.client.open_reader(&library, book).unwrap();
    assert_eq!(copy.position, Some(first));
}

/// The list can take the progress of the finished book while its reader is still open.
#[test]
fn a_kept_copy_opens_at_its_start_after_the_list_came_before_the_close() {
    let a = Mac::new("Sid's iMac");
    let b = Mac::new("Sid's MacBook");
    let (library, book) = a.library_with_books();
    let reader = a.client.open_reader(&library, book).unwrap();
    let place = |chapter: &String| ReadingPosition {
        chapter: chapter.clone(),
        offset: 1,
    };
    let (first, last) = (&reader.chapters[0], reader.chapters.last().unwrap());
    a.client
        .set_reading_position(&library, book, &place(first))
        .unwrap();
    a.client.close_reader(&library, book).unwrap();

    b.pair_with(&a, Level::Reading);
    b.client.open_reader(&library, book).unwrap();
    // The open makes the copy on a thread, and its last file is the place.
    let deadline = Instant::now() + Duration::from_secs(60);
    while !has_kept_place(&b.paths.app_support.join("Offline"), book) {
        assert!(Instant::now() < deadline, "the open made no copy");
        std::thread::sleep(Duration::from_millis(10));
    }
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();
    b.client
        .set_reading_position(&library, book, &place(last))
        .unwrap();
    b.client.record_progress(&library, book, 100.0).unwrap();
    let list = || {
        b.client
            .list_books(&library, &BookQuery::default())
            .unwrap()
    };
    let row = list().into_iter().find(|row| row.id == book).unwrap();
    assert_eq!(row.percent_read, Some(100.0));
    b.client.close_reader(&library, book).unwrap();
    list();

    a.server.release();

    let copy = b.client.open_reader(&library, book).unwrap();
    assert_eq!(copy.position, None);
}

/// True if a copy of `book` in the folder `offline` has its place.
fn has_kept_place(offline: &Path, book: BookId) -> bool {
    let folders = |dir: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default()
    };
    let place = format!("books/{}/position.json", book.0);
    folders(offline)
        .iter()
        .flat_map(|server| folders(server))
        .any(|library| library.join(&place).is_file())
}
