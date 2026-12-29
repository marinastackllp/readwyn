use super::*;

use ryn_host::jobs::JobSlot;

struct TestSlot {
    job: Mutex<Job>,
    shown: Mutex<Vec<Job>>,
}

impl JobSlot<Work> for TestSlot {
    fn change(&self, f: &mut dyn FnMut(&mut Job)) {
        let mut job = self.job.lock();
        f(&mut job);
        self.shown.lock().push(job.clone());
    }
    fn snapshot(&self) -> Job {
        self.job.lock().clone()
    }
    fn go_on(&self) -> bool {
        true
    }
    fn finish(&self, state: JobState, message: Option<String>) {
        let mut job = self.job.lock();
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
    assert_eq!(settled(book, &current(500), Vec::new()), None);
    assert_eq!(
        settled(book, &current(ryn_api::health::SMALL_COVER), asked()),
        None
    );
    assert_eq!(settled(book, &Current::default(), asked()), None);
}

fn open_store(home: &Path) -> Store {
    Store::open(
        &home.join("data"),
        &home.join("index.db"),
        Arc::new(ryn_store::SystemClock),
        "me",
    )
    .unwrap()
}

fn run_over(store: Arc<StoreLock>, home: &Path, books: &[BookId], start: usize) -> TestSlot {
    let library = LibraryId("library".into());
    let slot = TestSlot {
        job: Mutex::new(Job {
            id: JobId(1),
            kind: JobKind::FindCovers,
            library: library.clone(),
            state: JobState::Running,
            done: start as u32,
            total: books.len() as u32,
            percent: 0,
            current: None,
            step: None,
            seconds_left: None,
            message: None,
            warnings: Vec::new(),
            problem_books: 0,
            device: None,
        }),
        shown: Mutex::default(),
    };
    let context = Context {
        store,
        sources: Vec::new(),
        http: Arc::new(ryn_http::FakeHttp::new()),
        names: HashMap::new(),
        cache_root: home.join("cache"),
        thumbs: home.join("thumbs"),
        detail: |_, _| Err(ApiError::other("this run reads no book")),
    };
    let found = Mutex::new(Run {
        library,
        found: FoundCovers::default(),
        files: HashMap::new(),
    });
    run(&slot, &context, books, start, &found);
    slot
}

#[test]
fn a_store_that_is_poisoned_at_the_end_of_a_run_fails_the_job() {
    let home = tempfile::tempdir().unwrap();
    let store = Arc::new(StoreLock::new(open_store(home.path())));
    let held = store.clone();
    let panicked = std::thread::spawn(move || {
        let _guard = crate::lock_store(&held);
        panic!("a parser failed");
    })
    .join();
    assert!(panicked.is_err());
    let job = run_over(store, home.path(), &[], 0).snapshot();
    assert_eq!(job.state, JobState::Failed);
    assert!(job.message.is_some());
}

#[test]
fn a_run_that_goes_on_shows_its_progress_over_all_its_books() {
    let home = tempfile::tempdir().unwrap();
    let store = Arc::new(StoreLock::new(open_store(home.path())));
    let slot = run_over(store, home.path(), &[1, 2, 3, 4, 5].map(BookId), 2);
    assert_eq!(slot.snapshot().state, JobState::Done);
    let shown = slot.shown.lock();
    let mut after: Vec<_> = shown.iter().filter(|j| j.seconds_left.is_some()).collect();
    after.dedup_by_key(|job| job.done);
    let progress: Vec<_> = after.iter().map(|job| (job.done, job.percent)).collect();
    assert_eq!(progress, [(3, 60), (4, 80), (5, 100)]);
    let (last, before) = after.split_last().unwrap();
    assert_eq!(last.seconds_left, Some(0));
    assert!(before.iter().all(|job| job.seconds_left > Some(0)));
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

#[test]
fn a_cover_that_does_not_read_is_a_fault_not_no_cover() {
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(image_size(&dir.path().join("gone.jpg")), Ok(None)));
    let text = dir.path().join("cover.jpg");
    std::fs::write(&text, b"not an image").unwrap();
    assert!(matches!(image_size(&text), Ok(None)));
    #[cfg(target_os = "linux")]
    {
        let memory = std::path::PathBuf::from(format!("/proc/{}/mem", std::process::id()));
        assert!(image_size(&memory).is_err());
    }
}

#[test]
fn a_shorter_cover_does_not_replace_a_cover_with_a_large_print_profile() {
    let dir = tempfile::tempdir().unwrap();
    let mut cover = vec![0xFF, 0xD8];
    for _ in 0..9 {
        cover.extend([0xFF, 0xE2, 0xFF, 0xFF]);
        cover.extend([0; 0xFFFD]);
    }
    cover.extend([0xFF, 0xC0, 0x00, 0x11, 0x08]);
    cover.extend(2000u16.to_be_bytes());
    cover.extend(1300u16.to_be_bytes());
    cover.extend([3, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0]);
    let path = dir.path().join("cover.jpg");
    std::fs::write(&path, cover).unwrap();
    let store = open_store(dir.path());
    let current = Current::of(&store, Some(&path), BookId(1)).unwrap();
    assert!(!current.takes(500));
    assert!(current.takes(2001));
}
