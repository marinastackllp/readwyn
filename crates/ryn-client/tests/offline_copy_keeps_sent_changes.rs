//! A change that the user made in a kept book while the other Mac was away stays in the
//! kept copy after the queue went: the kept details of the book take each change that the
//! flush sent. So the next edit of a note in the copy starts from the note that reached
//! the other Mac, not from the old one.
//!
//! As in `tests/offline_flush.rs`: the business logic of the other Mac (`Core`) is the
//! server, and `Offline` is the part of the client that keeps the books and the queue.
//! `Client::open_reader` opens the copy with `Offline::open_reader` when the other Mac
//! cannot be reached, a change in the copy goes to the queue of `Offline`, and
//! `Client::check_connection` sends the queue with `Offline::flush`.

use std::path::Path;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::*;
use ryn_client::offline::Offline;
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_store::StepClock;

fn core(paths: &Paths) -> Arc<Core> {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
                secrets: Arc::new(MemorySecrets::default()),
                http: http.clone(),
                metadata_sources: Vec::new(),
                sync_services: ryn_core::default_sync_services(
                    http,
                    ryn_sync::DeveloperKey {
                        key: "k".into(),
                        secret: "s".into(),
                    },
                ),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    )
}

fn offline_at(dir: &Path) -> Offline {
    let offline = Offline::new(dir.to_owned());
    offline.set_server(Some("server"));
    offline
}

/// The highlights that the reader shows in the kept copy, in every chapter, and the
/// bookmarks of the copy.
fn copy_shows(
    offline: &Offline,
    library: &LibraryId,
    book: BookId,
) -> (Vec<PlacedHighlight>, Vec<Bookmark>) {
    let reader = offline.open_reader(library, book).unwrap();
    let mut all = Vec::new();
    for index in 0..reader.chapters.len() as u32 {
        all.extend(
            offline
                .reader_chapter(library, book, index)
                .unwrap()
                .highlights,
        );
    }
    offline.close_reader(library, book);
    (all, reader.bookmarks)
}

/// A library with one readable book on the other Mac, and a highlight with a note on a
/// chapter with text, with the index of that chapter.
fn library_with_a_note(core: &Core) -> (LibraryId, BookId, Annotation, u32) {
    ryn_fixtures::calibre::write_standard_library(&core.paths().home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let book = core
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|r| r.readable)
        .unwrap()
        .id;
    let (made, chapter) = (0..64)
        .find_map(|chapter| {
            core.create_highlight(
                &library,
                book,
                &NewHighlight {
                    chapter,
                    start: 0,
                    end: 20,
                    color: HighlightColor::Yellow,
                    note: Some("First thoughts.".into()),
                },
            )
            .ok()
            .map(|made| (made, chapter))
        })
        .expect("a chapter with text");
    (library, book, made, chapter)
}

/// The MacBook keeps the book: "Available offline".
fn keep(core: &Core, offline: &Offline, library: &LibraryId, book: BookId) {
    let detail = core.book(library, book).unwrap();
    let file = core.book_file(library, book).unwrap();
    offline.keep_book(library, &detail, &file, false).unwrap();
}

#[test]
fn a_note_sent_from_the_kept_copy_stays_in_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    let (library, book, made, _) = library_with_a_note(&core);
    let offline = offline_at(&dir.path().join("Offline"));
    keep(&core, &offline, &library, book);

    // First trip: the iMac cannot be reached. The book opens from its copy, and the user
    // rewrites the note in the reader.
    offline.open_reader(&library, book).unwrap();
    offline
        .queue_update(
            &library,
            book,
            &made.id,
            &HighlightChange::note(Some("Second thoughts, written on the train.".into())),
        )
        .unwrap();
    offline.close_reader(&library, book);
    // While the change waits, the copy shows the new note.
    let (during, _) = copy_shows(&offline, &library, book);
    assert_eq!(
        during
            .iter()
            .find(|h| h.id == made.id)
            .and_then(|h| h.note.as_deref()),
        Some("Second thoughts, written on the train."),
        "precondition: the copy shows the highlight with the queued note"
    );

    // Home: the iMac is back, and the queue goes.
    offline.flush(&*core).unwrap();
    assert!(offline.queued().is_empty());
    let on_server = core
        .book(&library, book)
        .unwrap()
        .annotations
        .into_iter()
        .find(|a| a.id == made.id)
        .expect("the highlight on the iMac");
    assert_eq!(
        on_server.note.as_deref(),
        Some("Second thoughts, written on the train.")
    );

    // Second trip, before the book opened online again: the kept copy opens.
    let (shown, _) = copy_shows(&offline, &library, book);
    let placed = shown
        .iter()
        .find(|h| h.id == made.id)
        .expect("the highlight shows in the kept copy");
    assert_eq!(
        placed.note.as_deref(),
        Some("Second thoughts, written on the train."),
        "after the queue went, the kept copy shows the old note again: the kept details \
         never take the changes that left the queue, so the next edit of the note in the \
         copy starts from the old note and writes it over the note of the first trip"
    );
    // The book screen while the iMac is away shows the sent note too.
    let screen = offline.detail_with_queue(&library, book).unwrap();
    assert_eq!(
        screen
            .annotations
            .iter()
            .find(|a| a.id == made.id)
            .and_then(|a| a.note.as_deref()),
        Some("Second thoughts, written on the train.")
    );
}

#[test]
fn highlights_and_bookmarks_sent_from_the_kept_copy_stay_in_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    let (library, book, made, chapter) = library_with_a_note(&core);
    let offline = offline_at(&dir.path().join("Offline"));
    keep(&core, &offline, &library, book);

    // First trip: a new highlight, a bookmark, and the delete of the old highlight.
    let reader = offline.open_reader(&library, book).unwrap();
    let new = offline
        .queue_highlight(
            &library,
            book,
            &NewHighlight {
                chapter,
                start: 0,
                end: 10,
                color: HighlightColor::Blue,
                note: Some("A new one.".into()),
            },
        )
        .unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[chapter as usize].clone(),
        offset: 0,
    };
    let bookmark = offline.queue_bookmark(&library, book, &position).unwrap();
    offline.queue_delete(&library, book, &made.id).unwrap();
    offline.close_reader(&library, book);

    // Home: the queue goes.
    offline.flush(&*core).unwrap();
    assert!(offline.queued().is_empty());

    // Second trip: the copy shows what the first trip made, and not what it deleted.
    let (shown, bookmarks) = copy_shows(&offline, &library, book);
    assert!(
        shown.iter().any(|h| h.id == new.id),
        "the highlight of the first trip is gone from the copy: {shown:?}"
    );
    assert!(
        !shown.iter().any(|h| h.id == made.id),
        "the highlight that the first trip deleted is back in the copy"
    );
    assert!(
        bookmarks.iter().any(|b| b.id == bookmark.id),
        "the bookmark of the first trip is gone from the copy: {bookmarks:?}"
    );

    // A removal of the bookmark on the next trip stays too.
    offline.open_reader(&library, book).unwrap();
    offline
        .queue_bookmark_removal(&library, book, &bookmark.id)
        .unwrap();
    offline.close_reader(&library, book);
    offline.flush(&*core).unwrap();
    let (_, bookmarks) = copy_shows(&offline, &library, book);
    assert!(
        !bookmarks.iter().any(|b| b.id == bookmark.id),
        "the bookmark that the second trip removed is back in the copy"
    );
}
