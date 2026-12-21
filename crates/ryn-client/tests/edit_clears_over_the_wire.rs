//! An edit that clears a field (`Some(None)`) keeps the clear on the wire. With Readwyn
//! server on, the app talks to the background server through the Unix socket; a paired
//! Mac talks over TCP. Both send `Call::EditDetails` and `Call::EditBooks` as JSON, where
//! `null` must read back as `Some(None)` ("remove the value"), not as `None` ("keep the
//! stored value").

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookEdit, BooksEdit, SeriesRef};
use ryn_client::Identity;
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

fn core(paths: &Paths) -> Arc<Core> {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock(),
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

/// The server of this Mac with its Unix socket (Readwyn server holds the libraries in a
/// process; the app reaches it through the socket), a library with one book whose
/// series, publisher, and description are set, and the app's side of the socket.
fn setup() -> (
    tempfile::TempDir,
    Arc<Core>,
    Arc<Server>,
    Arc<ryn_client::Wired>,
    ryn_api::LibraryId,
    ryn_api::BookId,
) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let core = core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), clock(), lock, "Mac A".into()).unwrap();
    server.start().unwrap();

    let library = core.create_library("Mine").unwrap().id;
    let file = dir.path().join("emma.epub");
    std::fs::write(
        &file,
        ryn_fixtures::books::epub(&ryn_fixtures::books::BookSpec::new("Emma", "Jane Austen")),
    )
    .unwrap();
    let book = core.add_books(&library, &[file]).unwrap().added[0];
    let set = BookEdit {
        series: Some(Some(SeriesRef {
            name: "Austen novels".into(),
            index: 4.0,
        })),
        publisher: Some(Some("John Murray".into())),
        description: Some(Some("A novel.".into())),
        ..BookEdit::default()
    };
    core.edit_details(&library, book, &set).unwrap();
    let detail = core.book(&library, book).unwrap();
    assert!(detail.row.series.is_some(), "setup: the series is set");
    assert!(detail.publisher.is_some(), "setup: the publisher is set");

    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: "Mac A".into(),
    };
    let wired = ryn_client::running_server(&core, &identity)
        .expect("the app reaches the server of this Mac through its Unix socket");
    (dir, core, server, wired, library, book)
}

#[test]
fn clearing_fields_in_edit_details_survives_the_socket() {
    let (_dir, core, _server, wired, library, book) = setup();
    // The edit sheet sends `Some(None)` for a field that the user emptied
    // (`ryn_api::edit_form`): "take the book out of its series", no publisher, no
    // description.
    let clear = BookEdit {
        series: Some(None),
        publisher: Some(None),
        description: Some(None),
        ..BookEdit::default()
    };
    let report = wired.edit_details(&library, book, &clear);
    assert!(report.is_ok(), "the save reports no error: {report:?}");
    let detail = core.book(&library, book).unwrap();
    assert_eq!(
        (
            detail.row.series.as_ref().map(|s| s.name.as_str()),
            detail.publisher.as_deref(),
            detail.description.as_deref()
        ),
        (None, None, None),
        "bug: an edit that clears the series, the publisher, and the description over the \
         socket (Readwyn server on) or from a paired Mac changes nothing, because \
         `BookEdit`'s `Some(None)` reads back from JSON as `None`"
    );
}

#[test]
fn taking_many_books_out_of_their_series_survives_the_socket() {
    let (_dir, core, _server, wired, library, book) = setup();
    let edit = BooksEdit {
        series: Some(None),
        ..BooksEdit::default()
    };
    let report = wired.edit_books(&library, &[book], &edit);
    assert!(report.is_ok(), "the save reports no error: {report:?}");
    assert_eq!(
        core.book(&library, book)
            .unwrap()
            .row
            .series
            .map(|s| s.name),
        None,
        "bug: \"Edit details…\" of many books with the series emptied, over the socket \
         (Readwyn server on) or from a paired Mac, leaves the books in their series, because \
         `BooksEdit`'s `Some(None)` reads back from JSON as `None`"
    );
}
