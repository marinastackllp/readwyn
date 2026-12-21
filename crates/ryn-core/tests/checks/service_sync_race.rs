//! A reading-service sync and the changes that the reader makes while it runs.

use std::sync::{Arc, Mutex, OnceLock, Weak};

use ryn_api::calls::*;
use ryn_api::{BookId, ReadingStatus, Timestamp};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_store::StepClock;
use ryn_sync::{BookState, Credentials, PendingAuth, RemoteBook, SyncError, SyncService};

const START: i64 = 1_800_000_000_000;
const PIRANESI: BookId = BookId(7);
/// The Goodreads ID that the standard calibre library gives Piranesi.
const REMOTE_ID: &str = "50202953";

type Hook = Box<dyn FnOnce(&Core) + Send>;

/// A reading service that keeps one book, and runs `during_fetch` while it "fetches"
/// the library: the time when the core holds no library lock.
struct FakeService {
    remote: Mutex<Vec<RemoteBook>>,
    core: OnceLock<Weak<Core>>,
    during_fetch: Mutex<Option<Hook>>,
}

impl SyncService for FakeService {
    fn id(&self) -> &'static str {
        "fake"
    }
    fn name(&self) -> &'static str {
        "Fake"
    }
    fn identifier_scheme(&self) -> &'static str {
        "goodreads"
    }
    fn developer_key(&self) -> ryn_api::DeveloperKeyState {
        ryn_api::DeveloperKeyState::NotNeeded
    }
    fn use_saved_key(&self, _key: Option<ryn_sync::DeveloperKey>) -> bool {
        false
    }
    fn changes_key(&self, _key: Option<&ryn_sync::DeveloperKey>) -> bool {
        false
    }
    fn check_key(&self, _key: &ryn_sync::DeveloperKey) -> Result<(), SyncError> {
        Ok(())
    }
    fn begin_auth(&self) -> Result<PendingAuth, SyncError> {
        Ok(PendingAuth {
            url: "https://fake.invalid/authorize".into(),
            token: "t".into(),
            secret: "s".into(),
        })
    }
    fn finish_auth(&self, _pending: &PendingAuth) -> Result<Credentials, SyncError> {
        Ok(Credentials {
            token: "user".into(),
            secret: "secret".into(),
        })
    }
    fn find_remote_id(
        &self,
        _credentials: &Credentials,
        _isbn: &str,
    ) -> Result<Option<String>, SyncError> {
        Ok(None)
    }
    fn work_ids(
        &self,
        _credentials: &Credentials,
        _book_ids: &[String],
    ) -> Result<std::collections::HashMap<String, String>, SyncError> {
        Ok(std::collections::HashMap::new())
    }

    fn fetch_library(&self, _credentials: &Credentials) -> Result<Vec<RemoteBook>, SyncError> {
        let hook = self.during_fetch.lock().unwrap().take();
        if let Some(hook) = hook {
            let core = self.core.get().and_then(Weak::upgrade).expect("the core");
            hook(core.as_ref());
        }
        Ok(self.remote.lock().unwrap().clone())
    }
    fn send_progress(
        &self,
        _: &ryn_sync::Credentials,
        _: &str,
        _: u8,
    ) -> Result<(), ryn_sync::SyncError> {
        Ok(())
    }

    fn push(
        &self,
        _credentials: &Credentials,
        _remote_id: &str,
        _remote: Option<&RemoteBook>,
        _local: &BookState,
    ) -> Result<(), SyncError> {
        Ok(())
    }
}

fn remote_piranesi(review: Option<&str>, updated_at: i64) -> RemoteBook {
    RemoteBook {
        remote_id: REMOTE_ID.into(),
        work_id: None,
        review_id: Some("r1".into()),
        isbn13: Some("9781635575637".into()),
        title: "Piranesi".into(),
        authors: vec!["Susanna Clarke".into()],
        state: BookState {
            status: Some(ReadingStatus::NextUp),
            shelves: vec!["favorites".into()],
            rating: None,
            review: review.map(str::to_owned),
            review_spoilers: false,
            percent_read: None,
            started_at: None,
            read_at: None,
        },
        updated_at: Some(Timestamp(updated_at)),
    }
}

#[test]
fn a_review_written_during_a_service_sync_is_not_overwritten_by_an_older_remote_state() {
    let dir = tempfile::tempdir().unwrap();
    let mut paths = Paths::for_home(&dir.path().join("home"));
    paths.mount_roots = vec![dir.path().join("Volumes")];
    std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
    ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));

    let clock = StepClock::at(START, 1);
    let service = Arc::new(FakeService {
        // On the service, Piranesi is on "next-up" since a day before the test.
        remote: Mutex::new(vec![remote_piranesi(None, START - 86_400_000)]),
        core: OnceLock::new(),
        during_fetch: Mutex::new(None),
    });
    let http = Arc::new(ryn_http::FakeHttp::new());
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: Arc::new(MemorySecrets::default()),
                http,
                metadata_sources: Vec::new(),
                sync_services: vec![service.clone() as Arc<dyn SyncService>],
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    service.core.set(Arc::downgrade(&core)).ok().unwrap();

    let lib = core.import_calibre(None).unwrap().library.id;
    core.begin_connect("fake").unwrap();
    core.finish_connect("fake").unwrap();

    // The first sync: both sides agree, and the book has a last-sync time.
    sync_all(&core, &lib, "fake").unwrap();
    assert_eq!(core.book(&lib, PIRANESI).unwrap().review, None);

    // Half an hour later, the reader writes a review on the service.
    *service.remote.lock().unwrap() = vec![remote_piranesi(
        Some("Written on the service"),
        START + 1_800_000,
    )];
    // An hour after the first sync, the reader starts a sync. While the sync fetches the
    // library from the service (it can take many seconds), the reader writes a review
    // of the same book in Readwyn: a newer change than the one on the service.
    clock.advance(3600);
    let library = lib.clone();
    *service.during_fetch.lock().unwrap() = Some(Box::new(move |core: &Core| {
        core.set_review(
            &library,
            PIRANESI,
            Some("My own review, written now".into()),
        )
        .unwrap();
    }));
    sync_all(&core, &lib, "fake").unwrap();

    // `ryn_sync::plan`, rule 3: if both sides changed since the last sync, the newer side
    // wins. The review of this Mac is the newer one.
    let review = core.book(&lib, PIRANESI).unwrap().review;
    assert_eq!(
        review.as_deref(),
        Some("My own review, written now"),
        "the sync applied the older state of the service over a review that the \
         reader wrote while the sync ran; the review is lost, and the next sync does not \
         send it because the sync time comes after it"
    );
}

/// A review of the sync, then the sync with each change that the review ticks at the start.
fn sync_all(
    core: &ryn_core::Core,
    library: &ryn_api::LibraryId,
    service: &str,
) -> ryn_api::ApiResult<ryn_api::ServiceSyncReport> {
    let preview = core.preview_service_sync(library, service)?;
    core.sync_service(library, service, &preview.picked())
}
