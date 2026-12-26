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

#[test]
fn a_queued_bookmark_with_a_long_entry_title_reaches_the_other_mac() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = core(&paths);
    let library = core.create_library("Books").unwrap().id;

    let long_title = format!(
        "Chapter One, in which {}",
        "the long road goes on and on past the hills ".repeat(100)
    );
    let mut spec = ryn_fixtures::books::BookSpec::new("The Long Road", "Ann Author");
    spec.chapters = vec![
        vec![
            "The first paragraph of the book, long enough to read.".into(),
            "The second paragraph of the book.".into(),
        ],
        vec!["The first paragraph of the second chapter.".into()],
    ];
    spec.toc = vec![(0, long_title), (1, "Chapter Two".into())];
    let file = dir.path().join("The Long Road.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let report = core.add_books(&library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    let book = report.added[0];

    let offline = offline_at(&dir.path().join("Offline"));
    let detail = core.book(&library, book).unwrap();
    let kept = core.book_file(&library, book).unwrap();
    offline
        .keep_book(&library, (&detail, 0), &kept, false)
        .unwrap();

    let reader = offline.open_reader(&library, book).unwrap();
    let mark = |index: usize| {
        let entry = &reader.toc[index];
        let position = ReadingPosition {
            chapter: reader.chapters[entry.chapter as usize].clone(),
            offset: entry.offset,
        };
        offline.queue_bookmark(&library, book, &position).unwrap()
    };
    let made = mark(0);
    let short = mark(1);
    assert!(
        made.title.as_deref().map_or(0, str::len) > 4096,
        "precondition: the bookmark of the copy has the long entry title: {:?}",
        made.title.as_deref().map(str::len)
    );
    offline.close_reader(&library, book);
    let again = offline.open_reader(&library, book).unwrap();
    assert!(again.bookmarks.iter().any(|b| b.id == made.id));
    offline.close_reader(&library, book);

    offline.flush(&*core).unwrap();
    assert!(offline.queued().is_empty(), "nothing waits any more");
    let bookmarks = core.book(&library, book).unwrap().bookmarks;
    assert!(
        bookmarks.iter().any(|b| b.id == short.id),
        "control: the bookmark with a short title reaches the other Mac: {bookmarks:?}"
    );
    assert!(
        bookmarks.iter().any(|b| b.id == made.id),
        "the bookmark made in the kept copy while the other Mac was away is lost: the \
         other Mac refuses its long title (MAX_BOOKMARK_TEXT), and the flush drops it; \
         the same bookmark made online is kept. Bookmarks on the other Mac: {bookmarks:?}"
    );
}
