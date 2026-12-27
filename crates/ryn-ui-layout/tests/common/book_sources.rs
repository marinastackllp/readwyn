use super::*;

/// What the server of a source and the queue answer. A test changes it while the page shows.
#[derive(Default)]
pub struct SourceAnswers {
    pub sources: Vec<BookSource>,
    pub list: Option<BookList>,
    pub kept: Option<Vec<BookEntry>>,
    /// `None`: an older server, which does not know the call.
    pub files: Option<BTreeMap<FileHash, BookId>>,
    pub queue: BookQueue,
    pub started: Vec<(Vec<String>, LibraryId)>,
    pub controls: Vec<BookQueueControl>,
    pub lists_asked: usize,
    pub files_asked: usize,
    pub covers_asked: Vec<FileHash>,
}

#[derive(Clone, Default)]
pub struct FakeSource(pub Arc<Mutex<SourceAnswers>>);

impl FakeSource {
    pub fn change<R>(&self, change: impl FnOnce(&mut SourceAnswers) -> R) -> R {
        change(&mut self.0.lock().unwrap())
    }

    pub fn set_queue(&self, queue: BookQueue) {
        self.change(|a| a.queue = queue);
    }

    pub fn started(&self) -> Vec<Vec<String>> {
        self.change(|a| a.started.iter().map(|(books, _)| books.clone()).collect())
    }

    pub fn controls(&self) -> Vec<BookQueueControl> {
        self.change(|a| a.controls.clone())
    }

    pub(super) fn list(&self) -> ApiResult<BookList> {
        self.change(|a| {
            a.lists_asked += 1;
            a.list.clone().ok_or_else(|| ApiError::other("no list"))
        })
    }

    pub(super) fn files(&self, asked: &[FileHash]) -> ApiResult<BTreeMap<FileHash, BookId>> {
        self.change(|a| {
            a.files_asked += 1;
            match &a.files {
                Some(files) => Ok(files
                    .iter()
                    .filter(|(hash, _)| asked.contains(hash))
                    .map(|(hash, book)| (hash.clone(), *book))
                    .collect()),
                None => Err(ApiError::other("unknown call")),
            }
        })
    }

    pub(super) fn cover(&self, cover: &SourceFile) {
        self.change(|a| a.covers_asked.push(cover.sha256.clone()));
    }

    /// The first book downloads at once. The result of a queue is for a test to set.
    pub(super) fn start(&self, source: &str, books: &[BookEntry], library: &LibraryId) {
        self.change(|a| {
            let ids = books.iter().map(|book| book.id.clone()).collect();
            a.started.push((ids, library.clone()));
            for entry in books {
                a.queue.total += entry.epub.size;
                a.queue.books.push(QueuedBook {
                    source: source.to_owned(),
                    entry: entry.id.clone(),
                    title: entry.title.clone(),
                    epub: entry.epub.clone(),
                    library: library.clone(),
                    state: QueuedBookState::Waiting,
                });
            }
            if a.queue.libraries.is_empty() {
                a.queue.libraries.push(home_added(0));
            }
            a.queue.state = BookQueueState::Running;
            if let Some(first) = a.queue.books.first_mut() {
                first.state = QueuedBookState::Downloading {
                    done: 0,
                    total: first.epub.size,
                };
            }
        });
    }

    pub(super) fn control(&self, control: &BookQueueControl) {
        self.change(|a| {
            a.controls.push(control.clone());
            match control {
                BookQueueControl::Stop => {
                    a.queue.state = BookQueueState::Stopped(BookQueueStop::User)
                }
                BookQueueControl::Continue => a.queue.state = BookQueueState::Running,
                BookQueueControl::DismissAll => a.queue = BookQueue::default(),
                BookQueueControl::Dismiss(key) => a.queue.books.retain(|book| book.key() != *key),
                BookQueueControl::EndShown => {
                    a.queue.state = match a.queue.books.is_empty() {
                        true => BookQueueState::Idle,
                        false => BookQueueState::Ended { shown: true },
                    }
                }
                _ => {}
            }
        });
    }
}

pub fn home_added(added: u32) -> BookQueueLibrary {
    BookQueueLibrary {
        id: LibraryId("home".into()),
        name: "Home library".into(),
        computer: None,
        added,
    }
}

pub fn source_file(n: usize, size: u64) -> SourceFile {
    SourceFile {
        sha256: FileHash::new(&format!("{n:064x}")).expect("64 digits"),
        size,
    }
}

pub fn source_entry(n: usize, title: &str, author: &str, genre: &str) -> BookEntry {
    BookEntry {
        id: format!("b{n}"),
        title: title.to_owned(),
        subtitle: None,
        authors: vec![author.to_owned()],
        translators: Vec::new(),
        year: Some(1874),
        language: "en".to_owned(),
        description: "A clockmaker promises a clock that will never need winding.".to_owned(),
        genres: vec![genre.to_owned()],
        words: 96_400,
        // The newest book is first on the page.
        added: format!("{:04}-12-01", 2999 - n),
        epub: source_file(n, 1_800_000),
        cover: source_file(100_000 + n, 90_000),
    }
}

pub fn source_entries() -> Vec<BookEntry> {
    let books = [
        ("The Harbour at Wexley", "Edith Marlowe", "Mystery"),
        ("The Grammar of Rivers", "Isidore Lacombe", "Science"),
        (
            "The Voyage of the Constance, and of Those Who Sailed in Her",
            "Elias Rudd",
            "Adventure",
        ),
        ("Barchester Towers", "Anthony Trollope", "Satire"),
        ("The Miller’s Orchards", "Agnes Fairweather", "Mystery"),
        ("The Clocks of Lindau", "Konrad Weissmann", "Adventure"),
        ("Evenings at Thornby", "Augustus Pell", "Short stories"),
        ("The Keeping of Bees", "Josiah Penhallow", "Nature"),
        (
            "Letters from the High Pass",
            "Margaret Thornbury",
            "Biography",
        ),
        ("The Old Observatory", "Clara Winterbourne", "Science"),
        ("The Warden", "Anthony Trollope", "Satire"),
        ("Doctor Thorne", "Anthony Trollope", "Satire"),
    ];
    let books = books.iter().enumerate();
    books
        .map(|(n, (title, author, genre))| source_entry(n + 1, title, author, genre))
        .collect()
}

pub fn source_list(state: BookListState, entries: Vec<BookEntry>) -> BookList {
    BookList {
        source: "classics".to_owned(),
        entries,
        state,
        arrived: None,
    }
}

pub fn classics() -> BookSource {
    BookSource {
        id: "classics".to_owned(),
        name: "Readwyn Classics".to_owned(),
        host: "books.example.com".to_owned(),
    }
}

/// The library has "Barchester Towers" as its book 1.
pub fn with_source(mut fake: Fake, entries: Vec<BookEntry>) -> Fake {
    fake.source = FakeSource(Arc::new(Mutex::new(SourceAnswers {
        sources: vec![classics()],
        list: Some(source_list(BookListState::Fresh, entries)),
        files: Some(BTreeMap::from([(source_file(4, 0).sha256, BookId(1))])),
        ..SourceAnswers::default()
    })));
    fake
}

pub fn queued_book(n: usize, title: &str, state: QueuedBookState) -> QueuedBook {
    QueuedBook {
        source: "classics".to_owned(),
        entry: format!("b{n}"),
        title: title.to_owned(),
        epub: source_file(n, 1_800_000),
        library: LibraryId("home".into()),
        state,
    }
}

/// "Downloading 4 of 12 books": three arrived, "The Clocks of Lindau" downloads, and eight wait.
pub fn book_queue(state: BookQueueState) -> BookQueue {
    let part = QueuedBookState::Downloading {
        done: 1_044_000,
        total: 1_800_000,
    };
    let mut books = vec![queued_book(6, "The Clocks of Lindau", part)];
    books.push(queued_book(
        1,
        "The Harbour at Wexley",
        QueuedBookState::Waiting,
    ));
    books.extend((20..27).map(|n| queued_book(n, "Another book", QueuedBookState::Waiting)));
    BookQueue {
        state,
        books,
        libraries: vec![home_added(3)],
        done: 7_400_000,
        total: 22_800_000,
        seconds_left: Some(52),
    }
}

pub fn failed_queue() -> BookQueue {
    let failed = QueuedBookState::Failed(BookQueueFault::DamagedFile);
    BookQueue {
        state: BookQueueState::Ended { shown: false },
        books: vec![queued_book(2, "The Grammar of Rivers", failed)],
        libraries: vec![home_added(11)],
        ..BookQueue::default()
    }
}

pub fn source_appearance(larger: LargerText) -> Appearance {
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = larger;
    appearance
}

/// The window with the page of the source.
pub fn open_source(
    cx: &mut TestAppContext,
    fake: Fake,
    larger: LargerText,
    width: f32,
    height: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, source_appearance(larger), width, height);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.open_book_source(cx));
    settle(vcx);
    (view, vcx)
}

/// The window looks at the queue again. A toast stays for some seconds after it.
pub fn look_at_queue(vcx: &mut VisualTestContext) {
    for _ in 0..12 {
        vcx.executor().advance_clock(Duration::from_millis(500));
        vcx.run_until_parked();
    }
    settle(vcx);
}

pub fn source_bounds(vcx: &mut VisualTestContext, name: &str) -> Option<Bounds<Pixels>> {
    vcx.debug_bounds(Box::leak(name.to_owned().into_boxed_str()))
}
