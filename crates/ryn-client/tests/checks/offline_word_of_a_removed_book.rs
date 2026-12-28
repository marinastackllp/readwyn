use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::health::BookMerge;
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

fn terms(core: &Core) -> Vec<String> {
    core.my_words(None)
        .unwrap()
        .groups
        .into_iter()
        .flat_map(|group| group.terms)
        .map(|word| word.term)
        .collect()
}

#[test]
fn a_word_saved_offline_stays_when_its_book_was_deleted_or_merged() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let rows = core.list_books(&library, &BookQuery::default()).unwrap();
    let readable: Vec<BookId> = rows.iter().filter(|r| r.readable).map(|r| r.id).collect();
    assert!(readable.len() >= 2, "the fixture has two readable books");
    let (merged, kept) = (readable[0], readable[1]);
    let deleted = rows
        .iter()
        .map(|r| r.id)
        .find(|id| *id != merged && *id != kept)
        .expect("the fixture has a third book");

    let offline = Offline::new(dir.path().join("Offline"));
    offline.set_server(Some("server"));

    offline
        .queue_word("forlornness", &library, deleted)
        .unwrap();
    offline
        .queue_word("sesquipedalian", &library, merged)
        .unwrap();
    assert_eq!(offline.pending().words, 2, "the two words wait");

    core.remove_book(&library, deleted).unwrap();
    core.merge_duplicates(
        &library,
        &BookMerge {
            keep: kept,
            others: vec![merged],
            files: Vec::new(),
        },
    )
    .unwrap();

    let server: &dyn Backend = &*core;
    offline.flush(server).unwrap();
    assert!(
        offline.queued().is_empty(),
        "the flush ended and left nothing in the queue"
    );

    let saved = terms(&core);
    assert!(
        saved.iter().any(|t| t == "forlornness") && saved.iter().any(|t| t == "sesquipedalian"),
        "the words that I saved to My Words offline are lost: the server refused each \
         queued save with NotFound (its book was deleted or merged on the other Mac), and \
         the flush dropped it from the queue. My Words has {saved:?}"
    );
}
