use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{Backend, BookId, BookQuery, LibraryId, SavedWord, Timestamp};
use ryn_client::offline::Offline;
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_store::StepClock;

const DAY: i64 = 24 * 60 * 60 * 1000;

struct Setup {
    dir: tempfile::TempDir,
    core: Arc<Core>,
    clock: Arc<StepClock>,
    library: LibraryId,
    books: Vec<BookId>,
}

impl Setup {
    fn new() -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(&dir.path().join("home"));
        let clock = StepClock::at(Timestamp::now().0, 1);
        let http = Arc::new(ryn_http::FakeHttp::new());
        let core = Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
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
        .unwrap();
        ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
        let library = core.import_calibre(None).unwrap().library.id;
        let rows = core.list_books(&library, &BookQuery::default()).unwrap();
        Setup {
            dir,
            core: Arc::new(core),
            clock,
            library,
            books: rows.iter().map(|row| row.id).collect(),
        }
    }

    fn offline(&self) -> Offline {
        let offline = Offline::new(self.dir.path().join("Offline"));
        offline.set_server(Some("server"));
        offline
    }

    fn flush(&self, offline: &Offline) {
        let server: &dyn Backend = &*self.core;
        offline.flush(server).unwrap();
        assert!(offline.queued().is_empty());
    }

    fn only_word(&self) -> SavedWord {
        let words = self.core.my_words(None).unwrap();
        let mut terms: Vec<SavedWord> = words.groups.into_iter().flat_map(|g| g.terms).collect();
        assert_eq!(terms.len(), 1, "{terms:?}");
        terms.remove(0)
    }

    fn book_of(&self, word: &SavedWord) -> Option<BookId> {
        word.book.as_ref().map(|book| book.book)
    }
}

#[test]
fn a_word_saved_offline_keeps_the_date_of_its_save() {
    let s = Setup::new();
    let offline = s.offline();
    let before = Timestamp::now();
    offline
        .queue_word("forlornness", &s.library, s.books[0])
        .unwrap();
    let after = Timestamp::now();

    s.clock.set(after.0 + 4 * DAY);
    s.flush(&offline);

    let saved_at = s.only_word().saved_at;
    assert!(
        before <= saved_at && saved_at <= after,
        "saved between {before:?} and {after:?}, shown as {saved_at:?}"
    );
}

#[test]
fn an_earlier_save_offline_wins_over_a_later_save_on_the_other_computer() {
    let s = Setup::new();
    let offline = s.offline();
    offline
        .queue_word("forlornness", &s.library, s.books[0])
        .unwrap();
    let after = Timestamp::now();

    s.clock.set(after.0 + 2 * DAY);
    s.core
        .save_word("forlornness", &s.library, s.books[1])
        .unwrap();
    s.clock.set(after.0 + 4 * DAY);
    s.flush(&offline);

    let word = s.only_word();
    assert_eq!(s.book_of(&word), Some(s.books[0]));
    assert!(word.saved_at <= after, "{word:?}");
}

#[test]
fn a_later_save_offline_changes_nothing_of_an_earlier_save_on_the_other_computer() {
    let s = Setup::new();
    let offline = s.offline();
    let now = Timestamp::now();
    s.clock.set(now.0 - 2 * DAY);
    s.core
        .save_word("forlornness", &s.library, s.books[1])
        .unwrap();
    let first = s.only_word();
    offline
        .queue_word("forlornness", &s.library, s.books[0])
        .unwrap();
    s.clock.set(now.0 + 4 * DAY);
    s.flush(&offline);

    assert_eq!(s.only_word(), first);
}
