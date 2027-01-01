use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::calls::*;
use ryn_api::{
    ApiError, ApiResult, BookId, ChangedNote, ErrorKind, HighlightColor, LibraryId, NewHighlight,
    PartialBackend, ReaderBook,
};
use ryn_client::offline::{Offline, Queued, Refused};
use ryn_core::Core;
use ryn_core::config::Paths;
use ryn_fixtures::BookSpec;
use ryn_http::FakeHttp;
use ryn_store::StepClock;

use crate::two_computers::{NOW, small_book};

pub struct OtherComputer {
    dir: tempfile::TempDir,
    pub paths: Paths,
    pub clock: Arc<StepClock>,
    pub core: Arc<Core>,
    pub library: LibraryId,
}

impl OtherComputer {
    pub fn new() -> OtherComputer {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(&dir.path().join("home"));
        let clock = StepClock::at(NOW, 1000);
        let core = core(&paths, &clock);
        let library = core.create_library("Books").unwrap().id;
        OtherComputer {
            dir,
            paths,
            clock,
            core,
            library,
        }
    }

    pub fn with_a_book() -> (OtherComputer, BookId) {
        let other = OtherComputer::new();
        let book = other.add(&small_book("The Long Road"));
        (other, book)
    }

    pub fn add(&self, spec: &BookSpec) -> BookId {
        let file = self.dir.path().join(format!("{}.epub", spec.title));
        std::fs::write(&file, ryn_fixtures::books::epub(spec)).unwrap();
        let report = self.core.add_books(&self.library, &[file]).unwrap();
        assert_eq!(report.added.len(), 1, "{report:?}");
        report.added[0]
    }

    pub fn started_again(&self) -> Arc<Core> {
        core(&self.paths, &self.clock)
    }

    pub fn offline(&self) -> Offline {
        let offline = Offline::new(self.offline_dir());
        offline.set_server(Some("server"));
        offline
    }

    pub fn offline_dir(&self) -> PathBuf {
        self.dir.path().join("Offline")
    }

    pub fn keep(&self, offline: &Offline, book: BookId) {
        let detail = self.core.book(&self.library, book).unwrap();
        let file = self.core.book_file(&self.library, book).unwrap();
        offline
            .keep_book(&self.library, (&detail, 0), &file, false)
            .unwrap();
    }
}

fn core(paths: &Paths, clock: &Arc<StepClock>) -> Arc<Core> {
    let http = Arc::new(FakeHttp::new());
    let services = crate::one_computer::services(clock.clone(), Arc::default(), http);
    Arc::new(Core::new(paths.clone(), services).unwrap())
}

pub fn highlight_with(note: Option<&str>) -> NewHighlight {
    NewHighlight {
        chapter: 0,
        start: 0,
        end: 20,
        color: HighlightColor::Yellow,
        note: note.map(str::to_owned),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    AnswerLost,
    AppStops,
}

/// As the client does it, for a computer that keeps no note.
pub fn take_refused(offline: &Offline) -> Vec<Refused> {
    offline.settle_refused(|_| Ok(HashSet::new())).unwrap();
    offline.take_refused().unwrap()
}

pub struct Calls {
    core: Arc<Core>,
    count: AtomicUsize,
    fault: Option<(usize, Fault)>,
}

impl Calls {
    pub fn to(core: &Arc<Core>) -> Calls {
        Calls {
            core: core.clone(),
            count: AtomicUsize::new(0),
            fault: None,
        }
    }

    pub fn with(core: &Arc<Core>, call: usize, fault: Fault) -> Calls {
        Calls {
            fault: Some((call, fault)),
            ..Calls::to(core)
        }
    }

    pub fn count(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }

    fn pass<T>(&self, call: impl FnOnce() -> ApiResult<T>) -> ApiResult<T> {
        let now = self.count.fetch_add(1, Ordering::SeqCst);
        let answer = call();
        match self.fault {
            Some((at, Fault::AnswerLost)) if at == now => {
                Err(ApiError::new(ErrorKind::Network, "the answer is lost"))
            }
            Some((at, Fault::AppStops)) if at == now => panic!("the app stops after call {now}"),
            _ => answer,
        }
    }
}

impl PartialBackend for Calls {
    fn send_queued(&self, mark: &str, change: &Queued) -> ApiResult<ChangedNote> {
        self.pass(|| self.core.send_queued(mark, change))
    }

    fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.pass(|| self.core.open_reader(library, book))
    }
}
