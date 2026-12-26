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

#[test]
fn a_note_made_offline_reaches_the_kept_book_of_a_merge() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let readable: Vec<BookId> = core
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .filter(|r| r.readable)
        .map(|r| r.id)
        .collect();
    assert!(readable.len() >= 2, "the fixture has two readable books");
    let (copy, kept) = (readable[0], readable[1]);

    let offline = Offline::new(dir.path().join("Offline"));
    offline.set_server(Some("server"));

    let detail = core.book(&library, copy).unwrap();
    let file = core.book_file(&library, copy).unwrap();
    offline
        .keep_book(&library, (&detail, 0), &file, false)
        .unwrap();
    let reader = offline.open_reader(&library, copy).unwrap();
    let local = (0..reader.chapters.len() as u32)
        .find_map(|chapter| {
            let new = NewHighlight {
                chapter,
                start: 0,
                end: 20,
                color: HighlightColor::Yellow,
                note: Some("My note from the train".into()),
            };
            offline.queue_highlight(&library, copy, &new).ok()
        })
        .expect("a chapter with text");
    offline.close_reader(&library, copy);
    assert_eq!(offline.pending().highlights, 1);

    core.merge_duplicates(
        &library,
        &BookMerge {
            keep: kept,
            others: vec![copy],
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

    let annotations = core.book(&library, kept).unwrap().annotations;
    let note = annotations
        .iter()
        .find(|a| a.id == local.id || a.text == local.text)
        .and_then(|a| a.note.clone());
    assert_eq!(
        note.as_deref(),
        Some("My note from the train"),
        "the highlight and note made offline on a book that the other Mac merged \
         meanwhile were refused by the server (the book is removed) and dropped from the \
         queue: they are on no book of the library, and the queue no longer has them"
    );
}
