use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

/// In the season of the card of year in review, in every time zone.
const DECEMBER_15_2026_NOON_UTC_MS: i64 = 1_797_336_000_000;

fn clock() -> Arc<StepClock> {
    StepClock::at(DECEMBER_15_2026_NOON_UTC_MS, 1000)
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

#[test]
fn a_change_after_turning_readwyn_server_off_in_december_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled: true,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();

    let background_core = core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let background =
        Server::with_lock(background_core.clone(), clock(), lock, "Mac A".into()).unwrap();
    background.start().unwrap();
    background.set_on_stop({
        let background = background.clone();
        move || background.release()
    });

    let app_core = core(&paths);
    let identity = Identity {
        mac_id: app_core.device_id().to_owned(),
        mac_name: "Mac A".into(),
    };
    let wired = ryn_client::running_server(&app_core, &identity)
        .expect("the app reaches the background server through its Unix socket");
    let client = Client::new(
        app_core.clone(),
        Host::Socket(wired),
        identity,
        Arc::new(MemorySecrets::default()),
        Arc::new(NoAgent),
    );

    let library = client.libraries().unwrap()[0].id.clone();
    let file: PathBuf = dir.path().join("emma.epub");
    std::fs::write(
        &file,
        ryn_fixtures::books::epub(&ryn_fixtures::books::BookSpec::new("Emma", "Jane Austen")),
    )
    .unwrap();
    let book = client.add_books(&library, &[file]).unwrap().added[0];

    client.year_review_card(&library).unwrap();

    client.set_rating(&library, book, Some(8)).unwrap();

    client.set_server_enabled(false).unwrap();
    assert!(
        client.in_process().is_some(),
        "setup: the app holds the libraries again"
    );

    client
        .set_review(&library, book, Some("A clever, funny book.".into()))
        .unwrap();
    let detail = client.book(&library, book).unwrap();
    assert_eq!(
        detail.review.as_deref(),
        Some("A clever, funny book."),
        "the review that I wrote after turning Readwyn server off is lost. The card of \
         year in review opened the library in the app's own core while the background \
         server held it; after the take-back the app writes with that stale store, its \
         record reuses a sequence number of the background server, and the cache skips it"
    );
}
