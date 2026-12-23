//! Fakes, books, devices, and other data that the tests share.

use super::*;
use std::time::Duration;

use ryn_view::state::Screen;

/// A backend with a Kobo that ejects, takes a book, and takes a new name.
pub struct Devices {
    /// Shared, so that a test changes the connected devices after the window opened.
    pub connected: Arc<Mutex<Vec<DeviceInfo>>>,
    pub known: Mutex<Vec<KnownDevice>>,
    pub renamed: Renames,
    pub ejected: Arc<Mutex<usize>>,
}

impl Devices {
    pub fn new(connected: Vec<DeviceInfo>) -> Devices {
        Devices {
            connected: Arc::new(Mutex::new(connected)),
            known: Mutex::new(vec![record()]),
            renamed: Arc::default(),
            ejected: Arc::default(),
        }
    }
}

impl ryn_api::PartialBackend for Devices {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(vec![row(1, "Middlemarch", &["George Eliot"])])
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        if book == BookId(1) {
            Ok(detail(row(1, "Middlemarch", &["George Eliot"])))
        } else {
            Err(ApiError::other("no book"))
        }
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(self.connected.lock().unwrap().clone())
    }
    fn sync_counts(&self, _: &LibraryId, _: &std::path::Path) -> ApiResult<SyncCounts> {
        let count = |changes| ChangeCount { changes, books: 1 };
        Ok(SyncCounts {
            from_device: count(9),
            to_device: count(4),
        })
    }
    fn device_books(&self, _: &LibraryId) -> ApiResult<DeviceContents> {
        Ok(DeviceContents {
            in_library: vec![BookId(1)],
            ..Default::default()
        })
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> {
        Ok(self.known.lock().unwrap().clone())
    }
    fn rename_device(&self, key: &str, name: Option<&str>) -> ApiResult<()> {
        self.renamed
            .lock()
            .unwrap()
            .push((key.to_owned(), name.map(str::to_owned)));
        for known in self.known.lock().unwrap().iter_mut() {
            if known.key == key
                && let Some(name) = name
            {
                known.name = name.to_owned();
                known.custom_name = Some(name.to_owned());
            }
        }
        Ok(())
    }
    fn eject_device(&self, _: &std::path::Path) -> ApiResult<()> {
        *self.ejected.lock().unwrap() += 1;
        self.connected.lock().unwrap().clear();
        Ok(())
    }
    fn send_to_device(&self, _: &LibraryId, books: &[BookId]) -> ApiResult<SendReport> {
        Ok(SendReport {
            copied: books.to_vec(),
            ..Default::default()
        })
    }
}

/// True on the systems whose screen reader says the description of the focused node when
/// it changes: Orca on AT-SPI. VoiceOver does not, and says the description with the focus.
pub const FOCUS_SAYS_ITS_DESCRIPTION: bool = cfg!(all(unix, not(target_os = "macos")));

pub const HEIGHT: f32 = 800.;

// "Eject device" of the toast after a send (BookSentEject.dc.html).
pub const MOUNT: &str = "/Volumes/KOBOeReader";

/// Each rename of a device: its key and its new name.
pub type Renames = Arc<Mutex<Vec<(String, Option<String>)>>>;

/// The step of the clock: the counting of the pages lays out a slice every 4 ms.
pub const STEP: Duration = Duration::from_millis(4);

pub const WIDTH: f32 = 1280.;

/// A highlight of Middlemarch at `start..end` of its one chapter, in `colour`.
pub fn anchored(id: &str, start: u32, end: u32, colour: HighlightColor) -> Annotation {
    let mut annotation = highlight(id, "Chapter 1");
    annotation.source = "mac".into();
    annotation.color = colour;
    annotation.anchor = Some(AnnotationAnchor {
        chapter: "c.xhtml".into(),
        start,
        end,
        ..AnnotationAnchor::default()
    });
    annotation
}

/// A comic with one page.
pub fn one_page_comic() -> ComicBook {
    ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper #1".into(),
        pages: vec![ComicPage {
            name: "p01.jpg".into(),
            width: 1000,
            height: 1500,
            spread: false,
        }],
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    }
}

/// Middlemarch with `annotations`, whose changes the backend stores.
pub fn annotated_middlemarch(annotations: Vec<Annotation>) -> Fake {
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.row.highlights = annotations.len() as u32;
    book.annotations = annotations;
    let mut fake = Fake::new(vec![book]);
    fake.stored_highlights = true;
    fake
}

pub fn contents() -> DeviceContents {
    DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    }
}

pub fn device_book(title: &str, author: &str, path: &str) -> DeviceBookInfo {
    DeviceBookInfo {
        title: title.into(),
        author: Some(author.into()),
        path: path.into(),
        on_card: false,
        percent_read: None,
        in_device_database: true,
        size: Some(2_000_000),
    }
}

pub fn eliot_books() -> Fake {
    Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Silas Marner", &["George Eliot"])),
    ])
}

/// Escape on the screen of the place `place` shows the Library.
pub fn escape_on_place_shows_the_library(place: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    press_place(&view, vcx, place);
    press(vcx, "escape");
    settle(vcx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library,
        "Escape on {place}"
    );
}

/// The books of the 3D library (`tests/library3d.rs`).
pub fn fake_3d() -> Fake {
    let mut fake = Fake::new(vec![detail(row(
        1,
        "A Winter in Ostrava Road",
        &["Ingrid Greer"],
    ))]);
    fake.facets.total = 22;
    fake.books_3d = (1..=22)
        .map(|i| Library3dBook {
            language: None,
            spine_ratio: None,
            id: BookId(i),
            title: "Gardens of the North".into(),
            authors: vec!["Ann Lee".into()],
            surname: "Lee".into(),
            series: None,
            year: Some(1989),
            pages: Some(333),
            genre: Genre::LiteraryFiction,
            genre_chosen: false,
            has_cover: false,
            cover_color: None,
            readable: true,
            status: Some(ReadingStatus::ToRead),
            percent_read: None,
        })
        .collect();
    fake
}

pub fn finished(id: u64, title: &str, day: u8) -> FinishedBook {
    FinishedBook {
        library: LibraryId("home".into()),
        row: row(id, title, &["George Eliot"]),
        finished: Day::new(2026, 10, day),
        rating: None,
        pages: None,
    }
}

pub fn herbert_review() -> YearReview {
    YearReview {
        year: 2025,
        shelf: Vec::new(),
        authors: None,
        cards: vec![
            ReviewCard::Totals {
                seconds: 200 * 3600,
                finished: 30,
                pages: 9000,
                covers: Vec::new(),
            },
            ReviewCard::LongestStreak {
                streak: Streak {
                    days: 40,
                    first: Day::new(2025, 3, 1),
                    last: Day::new(2025, 4, 9),
                },
            },
            ReviewCard::Summary {
                seconds: 200 * 3600,
                finished: 30,
                pages: 9000,
                longest_streak: Some(40),
                top_author: Some("Frank Herbert".into()),
                top_genre: Some("Science fiction".into()),
                covers: Vec::new(),
            },
        ],
    }
}

pub fn highlight_change() -> SyncItem {
    SyncItem::AddHighlight {
        text: "Something there is that doesn’t love a wall".into(),
        version: HighlightVersion {
            note: None,
            color: HighlightColor::Yellow,
        },
    }
}

pub fn highlight_item() -> SyncItem {
    SyncItem::AddHighlight {
        text: "If we had a keen vision and feeling of all ordinary human life.".into(),
        version: HighlightVersion {
            note: None,
            color: HighlightColor::Yellow,
        },
    }
}

/// One book with two highlights in one chapter: a yellow one on p. 1 with a note, then a
/// green one on p. 2.
pub fn highlights_fake() -> Fake {
    let mut row = row(3, "The Keeper's Almanac", &["Wren Ashdown"]);
    row.highlights = 2;
    row.notes = 1;
    let mut detail = detail(row);
    let mut tea = highlight("tea", "The Lamp Room");
    tea.text = "The log book lay open on the table beside a cold cup of tea.".into();
    tea.note = Some("Ask about the tea".into());
    tea.page = Some(PageNumber::Print("1".into()));
    tea.chapter_progress = 0.1;
    let mut gulls = highlight("gulls", "The Lamp Room");
    gulls.text = "Gulls settled on the gallery rail and watched the water.".into();
    gulls.color = HighlightColor::Green;
    gulls.page = Some(PageNumber::Print("2".into()));
    gulls.chapter_progress = 0.5;
    detail.annotations = vec![tea, gulls];
    Fake::new(vec![detail])
}

pub fn kobo() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        firmware: Some("4.41.23145".into()),
        key: Some("kobo:1".into()),
        free_bytes: Some(11_200_000_000),
        book_count: Some(34),
        ..Default::default()
    }
}

pub fn kobo_counts_fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    let count = |changes, books| ChangeCount { changes, books };
    fake.counts = Some(SyncCounts {
        from_device: count(8, 3),
        to_device: count(5, 4),
    });
    fake
}

/// The books with a Kobo that has 8 changes from the device and 5 to it.
pub fn kobo_fake() -> Fake {
    let mut fake = eliot_books();
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    fake.counts = Some(sync_counts());
    fake
}

pub fn kobo_with_id() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        id: Some("1".into()),
        key: Some("kobo:1".into()),
        book_count: Some(34),
        ..Default::default()
    }
}

pub fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

pub fn libra_kobo() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Libra Colour".into()),
        firmware: Some("4.45".into()),
        id: Some("1".into()),
        key: Some("kobo:1".into()),
        free_bytes: Some(28_800_000_000),
        capacity_bytes: Some(32_000_000_000),
        book_count: Some(22),
        ..Default::default()
    }
}

pub fn middlemarch() -> Fake {
    Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))])
}

pub fn middlemarch_on_shelves() -> Fake {
    let mut books = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    books.facets.total = 1;
    books.facets.shelves = vec![
        FacetValue {
            value: "Book club".into(),
            count: 2,
        },
        FacetValue {
            value: "favorites".into(),
            count: 2,
        },
    ];
    books
}

/// A change of the progress of Middlemarch, from the device.
pub fn middlemarch_progress(id: u32) -> SyncRow {
    SyncRow {
        id,
        book: BookId(1),
        book_title: "Middlemarch".into(),
        item: SyncItem::Field {
            field: SyncField::Progress,
            from: Some("18%".into()),
            to: "22% · ~p. 196".into(),
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

pub fn middlemarch_with_genres() -> BookDetail {
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.genres = vec!["Classics".into(), "Ciencia ficción".into()];
    detail.tags = vec!["book club".into()];
    detail
}

/// A voice of English.
pub fn natural_voice(id: &str, name: &str, accent: &str) -> VoiceOption {
    VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: "en-US".into(),
        accent: accent.into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
    }
}

pub fn numbered_books(n: u64) -> Vec<BookDetail> {
    (1..=n)
        .map(|i| detail(row(i, &format!("Book {i}"), &["Anon"])))
        .collect()
}

/// October 2026: one book finished with a rating of four and a half stars, two authors
/// with time read, and the year in review of 2025.
pub fn october() -> ReadingStats {
    let first = Day::new(2026, 10, 1);
    ReadingStats {
        range: StatsRange::Month,
        first,
        last: Day::new(2026, 10, 31),
        previous: Some(Day::new(2026, 9, 30)),
        next: None,
        today: Day::new(2026, 10, 22),
        elapsed_days: 22,
        seconds: 21 * 3600,
        undated_seconds: 0,
        bars: (0..31)
            .map(|i| StatsBar {
                first: first.plus(i),
                seconds: (i as u64 % 5) * 900,
            })
            .collect(),
        finished: vec![FinishedBook {
            library: LibraryId("home".into()),
            row: row(7, "Dune", &["Frank Herbert"]),
            finished: Day::new(2026, 10, 3),
            rating: Some(18),
            pages: None,
        }],
        finished_count: 1,
        finished_before: Some(0),
        pages: 880,
        paged_books: 1,
        words: 316_000,
        counted_books: 1,
        current_streak: 7,
        longest_streak: None,
        words_per_minute: Some(284),
        by_hour: (0..24).map(|h| h * 60).collect(),
        by_weekday: vec![1, 2, 3, 4, 5, 6, 7],
        total_seconds: 21 * 3600,
        average_seconds: Some(21 * 3600 / 22),
        busiest_hour: Some(23),
        busiest_weekday: Some(6),
        authors: TopLists {
            by_time: vec![
                top_entry("Frank Herbert", 69 * 3600 + 23 * 60, 1),
                top_entry("Wren Ashdown", 54 * 3600, 0),
            ],
            by_books: vec![top_entry("Frank Herbert", 69 * 3600 + 23 * 60, 1)],
        },
        genres: TopLists {
            by_time: vec![top_entry("Science fiction", 66 * 3600, 1)],
            by_books: vec![],
        },
        series: TopLists::default(),
        average_rating: Some(4.5),
        rated_books: 1,
        review_years: vec![2025],
    }
}

pub fn preview(id: u64, direction: SyncDirection, rows: Vec<SyncRow>) -> SyncPreview {
    SyncPreview {
        id,
        direction,
        device_name: "Kobo Clara 2E".into(),
        rows,
        notes: vec![],
        left_out: vec![],
        left_out_rows: vec![],
        unread_highlights: vec![],
        notice: None,
    }
}

pub fn progress_from_nothing() -> SyncItem {
    SyncItem::Field {
        field: SyncField::Progress,
        from: None,
        to: "1%".into(),
    }
}

pub fn progress_item() -> SyncItem {
    SyncItem::Field {
        field: SyncField::Progress,
        from: Some("18%".into()),
        to: "22%".into(),
    }
}

/// A change of the progress of `title` (book `book`).
pub fn progress_row(id: u32, book: u64, title: &str) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: title.into(),
        item: SyncItem::Field {
            field: SyncField::Progress,
            from: Some("18%".into()),
            to: "22% · ~p. 196".into(),
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

/// The record of the Kobo in the libraries: it synced 31 books.
pub fn record() -> KnownDevice {
    KnownDevice {
        key: "kobo:1".into(),
        name: "Kobo Clara 2E".into(),
        custom_name: None,
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: Timestamp::parse_rfc3339("2024-03-14T10:00:00Z").expect("a time"),
        last_synced: Some(Timestamp::parse_rfc3339("2026-08-02T10:00:00Z").expect("a time")),
        books: 31,
        connected: None,
    }
}

pub fn scroll_settings() -> ReaderSettings {
    ReaderSettings {
        view: ReadingView::Scroll,
        ..ReaderSettings::default()
    }
}

/// The two books on three shelves, in English, and with the smart shelf "Short books":
/// the Filter panel shows two shelves and "Show all 4 shelves".
pub fn shelves_fake() -> Fake {
    let mut books = two_books_counted();
    books.facets.shelves = vec![value("Alpha", 1), value("Beta", 1), value("Gamma", 1)];
    books.facets.languages = vec![value("eng", 2)];
    books.facets.smart_shelves = vec![SmartShelf {
        id: "a".into(),
        name: "Short books".into(),
        count: 1,
        ..SmartShelf::default()
    }];
    books
}

/// How alike two texts are, from 0 to 1, without regard to case: twice the characters of
/// the longest common blocks, found again on each side of a block, over the characters of
/// both texts. Orca 46 compares the name and the description of a control in this way, and
/// leaves out a description at 0.5 or more (`first_run.rs`, `library_window.rs`).
pub fn similarity(a: &str, b: &str) -> f64 {
    fn matching(a: &[char], b: &[char]) -> usize {
        let (mut best, mut at_a, mut at_b) = (0, 0, 0);
        for i in 0..a.len() {
            for j in 0..b.len() {
                let mut k = 0;
                while i + k < a.len() && j + k < b.len() && a[i + k] == b[j + k] {
                    k += 1;
                }
                if k > best {
                    (best, at_a, at_b) = (k, i, j);
                }
            }
        }
        if best == 0 {
            return 0;
        }
        best + matching(&a[..at_a], &b[..at_b]) + matching(&a[at_a + best..], &b[at_b + best..])
    }
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    2.0 * matching(&a, &b) as f64 / (a.len() + b.len()) as f64
}

pub fn stats_fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.libraries.push(library("kids", "Kids"));
    fake.stats = Some(october());
    fake.review = Some(herbert_review());
    fake
}

pub fn sync_counts() -> SyncCounts {
    let count = |changes, books| ChangeCount { changes, books };
    SyncCounts {
        from_device: count(8, 3),
        to_device: count(5, 4),
    }
}

/// A Kobo with 8 changes from the device and 5 to it, and a review of the changes from
/// the device.
pub fn sync_fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    let count = |changes, books| ChangeCount { changes, books };
    fake.counts = Some(SyncCounts {
        from_device: count(8, 3),
        to_device: count(5, 4),
    });
    fake.sync = Some(SyncPreview {
        id: 1,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![middlemarch_progress(1), middlemarch_progress(2)],
        notes: vec![],
        left_out: vec![],
        left_out_rows: vec![],
        unread_highlights: vec![],
        notice: None,
    });
    fake
}

/// A Kobo with 8 changes from the device and 5 to it. The review from the device has two
/// books: Middlemarch with two changes of its progress, then Silas Marner with one.
pub fn sync_fake_two_books() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Silas Marner", &["George Eliot"])),
    ]);
    fake.devices = vec![kobo()];
    fake.contents = Some(contents());
    fake.counts = Some(sync_counts());
    fake.sync = Some(preview(
        1,
        SyncDirection::FromDevice,
        vec![
            sync_row(1, 1, "Middlemarch", progress_item()),
            sync_row(2, 1, "Middlemarch", progress_item()),
            sync_row(3, 2, "Silas Marner", progress_item()),
        ],
    ));
    fake
}

/// A Kobo with 8 changes from the device and 5 to it. The review from the device has two
/// books: Middlemarch with a change of its progress and a highlight, then Silas Marner with
/// a change of its progress. The lines are: 0 Middlemarch, 1 and 2 its changes, 3 Silas
/// Marner, 4 its change.
pub fn sync_fake_with_highlight() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Silas Marner", &["George Eliot"])),
    ]);
    fake.devices = vec![kobo()];
    fake.contents = Some(contents());
    fake.counts = Some(sync_counts());
    fake.sync = Some(preview(
        1,
        SyncDirection::FromDevice,
        vec![
            sync_row(1, 1, "Middlemarch", progress_item()),
            sync_row(2, 1, "Middlemarch", highlight_item()),
            sync_row(3, 2, "Silas Marner", progress_item()),
        ],
    ));
    fake
}

/// A Kobo with two books that the library does not have, and a review from the device of
/// two books: Middlemarch with its progress, two words, and a highlight, then Silas Marner
/// with its progress and a word. The lines are: 0 Middlemarch, 1 to 4 its changes, 5
/// Silas Marner, 6 and 7 its changes.
pub fn sync_fake_with_words() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Silas Marner", &["George Eliot"])),
    ]);
    fake.devices = vec![libra_kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1), BookId(2)],
        not_in_library: vec![
            device_book(
                "Sunrise on the Reaping",
                "Suzanne Collins",
                "Sunrise.kepub.epub",
            ),
            device_book("Meditations", "Marcus Aurelius", "Meditations.epub"),
        ],
        registered: None,
        not_yet_added: 0,
    });
    let count = |changes, books| ChangeCount { changes, books };
    fake.counts = Some(SyncCounts {
        from_device: count(6, 2),
        to_device: count(0, 0),
    });
    fake.sync = Some(SyncPreview {
        id: 1,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Libra Colour".into(),
        rows: vec![
            sync_row(1, 1, "Middlemarch", progress_from_nothing()),
            sync_row(2, 1, "Middlemarch", word("ineffable")),
            sync_row(3, 1, "Middlemarch", word("petrichor")),
            sync_row(4, 1, "Middlemarch", highlight_change()),
            sync_row(5, 2, "Silas Marner", progress_from_nothing()),
            sync_row(6, 2, "Silas Marner", word("sonder")),
        ],
        notes: vec![],
        left_out: vec![],
        left_out_rows: vec![],
        unread_highlights: vec![],
        notice: None,
    });
    fake
}

pub fn sync_row(id: u32, book: u64, title: &str, item: SyncItem) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: title.into(),
        item,
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

/// A library with a shelf and a tag: the Filter panel shows "Find a tag".
pub fn tagged_library() -> Fake {
    let mut middlemarch = row(1, "Middlemarch", &["George Eliot"]);
    middlemarch.shelves = vec!["Victorian".into()];
    let mut books = Fake::new(vec![
        detail(middlemarch),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books.facets.shelves = vec![value("Victorian", 1)];
    books.facets.tags = vec![value("classic", 2)];
    books.facets.authors = vec![value("George Eliot", 1), value("Jane Austen", 1)];
    books
}

/// Three books with the tag "book club", and a publisher on the first only: the
/// publishers are mixed values, the series is none.
pub fn three_books() -> Fake {
    let mut details: Vec<BookDetail> = (1..=3)
        .map(|i| detail(row(i, &format!("Book {i}"), &["Anon"])))
        .collect();
    for book in &mut details {
        book.tags = vec!["book club".into()];
    }
    details[0].publisher = Some("Penguin".into());
    Fake::new(details)
}

pub fn top_entry(name: &str, seconds: u64, books: u32) -> TopEntry {
    TopEntry {
        key: name.into(),
        name: name.into(),
        seconds,
        books,
    }
}

/// Middlemarch and Persuasion, on the shelves Book club and favorites, with the tags
/// Classic and Novel and the authors George Eliot and Jane Austen.
pub fn two() -> Fake {
    let mut books = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books.facets.shelves = vec![value("Book club", 2), value("favorites", 2)];
    books.facets.tags = vec![value("Classic", 2), value("Novel", 1)];
    books.facets.authors = vec![value("George Eliot", 1), value("Jane Austen", 1)];
    books
}

pub fn two_books() -> Fake {
    Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ])
}

/// Two books: Middlemarch and Persuasion.
pub fn two_books_counted() -> Fake {
    let mut books = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books
}

/// A Kobo with 8 changes from the device and 5 to it. Its review from the device has the
/// changes of Middlemarch.
pub fn two_books_review_fake() -> Fake {
    let mut fake = two_books_counted();
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    let count = |changes, books| ChangeCount { changes, books };
    fake.counts = Some(SyncCounts {
        from_device: count(8, 3),
        to_device: count(5, 4),
    });
    fake.sync = Some(preview(
        1,
        SyncDirection::FromDevice,
        vec![
            progress_row(1, 1, "Middlemarch"),
            progress_row(2, 1, "Middlemarch"),
        ],
    ));
    fake
}

/// Two highlights: a yellow one near the start of the chapter and a pink one further on.
pub fn two_highlights() -> Vec<Annotation> {
    let mut later = anchored("gulls", 12000, 12040, HighlightColor::Pink);
    later.text = "However, Dorothea was crying.".into();
    vec![anchored("tea", 200, 260, HighlightColor::Yellow), later]
}

pub fn value(value: &str, count: u32) -> FacetValue {
    FacetValue {
        value: value.into(),
        count,
    }
}

/// Two books. Middlemarch is on the shelf Victorian; the library knows the shelf and the
/// author, so the Filter panel shows them.
pub fn victorian_library() -> Fake {
    let mut middlemarch = row(1, "Middlemarch", &["George Eliot"]);
    middlemarch.shelves = vec!["Victorian".into()];
    let mut books = Fake::new(vec![
        detail(middlemarch),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books.facets.authors = vec![FacetValue {
        value: "George Eliot".into(),
        count: 1,
    }];
    books.facets.shelves = vec![FacetValue {
        value: "Victorian".into(),
        count: 1,
    }];
    books
}

/// Middlemarch, on the shelf Victorian, and Persuasion.
pub fn victorian_shelf() -> Fake {
    let mut middlemarch = row(1, "Middlemarch", &["George Eliot"]);
    middlemarch.shelves = vec!["Victorian".into()];
    let mut books = Fake::new(vec![
        detail(middlemarch),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books.facets.shelves = vec![FacetValue {
        value: "Victorian".into(),
        count: 1,
    }];
    books
}

/// The connection to another device that waits for the code of a pairing.
pub fn waiting_for_code(state: LinkState) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "127.0.0.1:7410".into(),
        },
        state,
        name: "Mac A".into(),
        level: Some(Level::Reading),
        message: None,
        asked_for: None,
        headless: true,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
    }
}

pub fn word(word: &str) -> SyncItem {
    SyncItem::AddWord { word: word.into() }
}
