use super::*;

use ryn_host::jobs::JobSlot;

/// A job of a test: no list, no hold, and no thread.
struct TestSlot(Mutex<Job>);

impl JobSlot<Work> for TestSlot {
    fn change(&self, f: &mut dyn FnMut(&mut Job)) {
        f(&mut self.0.lock());
    }
    fn snapshot(&self) -> Job {
        self.0.lock().clone()
    }
    fn go_on(&self) -> bool {
        true
    }
    fn finish(&self, state: JobState, message: Option<String>) {
        let mut job = self.0.lock();
        job.state = state;
        job.message = message;
    }
    fn set_work(&self, _: Box<dyn Fn() -> Work + Send + Sync>) {}
    fn spawn(self: Arc<Self>, _: &str, work: Box<dyn FnOnce(&Slot) + Send>) -> ApiResult<()> {
        work(&*self);
        Ok(())
    }
    fn add_warnings(&self, _: Vec<String>) {}
    fn set_last_write(&self, _: Box<dyn FnOnce(JobState) -> ApiResult<()> + Send>) {}
    fn run_here(&self, work: &mut dyn FnMut(&Slot)) {
        work(self);
    }
    fn end_on_caller(&self) {}
}

fn current(height: u32) -> Current {
    Current {
        path: Some(PathBuf::from(format!("/blobs/{}.jpg", "a".repeat(64)))),
        size: Some(CoverSize { width: 100, height }),
        origin: None,
    }
}

#[test]
fn only_a_search_of_some_source_settles_a_small_cover() {
    let book = BookId(1);
    let asked = || vec!["openlibrary".to_owned()];
    let Some(Event::TallerCoverNotFound { cover, sources, .. }) =
        settled(book, &current(500), asked())
    else {
        panic!("a small cover is settled");
    };
    assert_eq!(cover.file_name(), format!("{}.jpg", "a".repeat(64)));
    assert_eq!(sources, asked());
    // No source asked, a cover that is not small, and no cover settle nothing.
    assert_eq!(settled(book, &current(500), Vec::new()), None);
    assert_eq!(
        settled(book, &current(ryn_api::health::SMALL_COVER), asked()),
        None
    );
    assert_eq!(settled(book, &Current::default(), asked()), None);
}

#[test]
fn a_store_that_is_poisoned_at_the_end_of_a_run_fails_the_job() {
    let home = tempfile::tempdir().unwrap();
    let store = Store::open(
        &home.path().join("data"),
        &home.path().join("index.db"),
        Arc::new(ryn_store::SystemClock),
        "me",
    )
    .unwrap();
    let store = Arc::new(StoreLock::new(store));
    let held = store.clone();
    let panicked = std::thread::spawn(move || {
        let _guard = crate::lock_store(&held);
        panic!("a parser failed");
    })
    .join();
    assert!(panicked.is_err());

    let library = LibraryId("library".into());
    let slot = TestSlot(Mutex::new(Job {
        id: JobId(1),
        kind: JobKind::FindCovers,
        library: library.clone(),
        state: JobState::Running,
        done: 0,
        total: 0,
        percent: 0,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: Vec::new(),
        problem_books: 0,
        device: None,
    }));
    let context = Context {
        store,
        sources: Vec::new(),
        http: Arc::new(ryn_http::FakeHttp::new()),
        names: HashMap::new(),
        cache_root: home.path().join("cache"),
        thumbs: home.path().join("thumbs"),
        detail: |_, _| Err(ApiError::other("a run without books reads no book")),
    };
    let found = Mutex::new(Run {
        library,
        found: FoundCovers::default(),
        files: HashMap::new(),
    });

    run(&slot, &context, &[], 0, &found);

    let job = slot.snapshot();
    assert_eq!(job.state, JobState::Failed);
    assert!(job.message.is_some());
}

#[test]
fn a_found_cover_in_a_cache_that_went_away_makes_no_folder() {
    let dir = tempfile::tempdir().unwrap();
    let cache_root = dir.path().join("cache");
    let error = keep_found(&cache_root, b"cover", "jpg").unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::FolderGone.message());
    assert!(!cache_root.exists());
}

#[test]
fn a_found_cover_leaves_only_its_file_and_sweeps_a_file_that_a_stopped_process_left() {
    let dir = tempfile::tempdir().unwrap();
    let folder = found_folder(dir.path());
    std::fs::create_dir(&folder).unwrap();
    let stopped = folder.join(".cover.999999999-1.tmp");
    std::fs::write(&stopped, b"half").unwrap();
    let path = keep_found(dir.path(), b"cover", "jpg").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"cover");
    let names: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(names, [path]);
}

/// A cover that does not read for a fault of the computer stops the step with the fault: a
/// fetch never takes a disk error for a book without a cover, and never replaces a tall
/// cover because of it (`docs/storage.md`, "Faults of the computer"). A cover file that is
/// gone from a folder that is there counts as no cover; a file that is no image has no size.
#[test]
fn a_cover_that_does_not_read_is_a_fault_not_no_cover() {
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(image_size(&dir.path().join("gone.jpg")), Ok(None)));
    let text = dir.path().join("cover.jpg");
    std::fs::write(&text, b"not an image").unwrap();
    assert!(matches!(image_size(&text), Ok(None)));
    // The memory file of this process opens and is a regular file; its read at the start
    // fails with an error of the system (Linux).
    #[cfg(target_os = "linux")]
    {
        let memory = std::path::PathBuf::from(format!("/proc/{}/mem", std::process::id()));
        assert!(image_size(&memory).is_err());
    }
}
